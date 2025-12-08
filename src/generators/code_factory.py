# src/generators/code_factory.py
import asyncio
import json
import uuid
from datetime import datetime
from typing import Dict, List, Tuple
import requests
import zipfile
from io import BytesIO
from src.quality.code_validator import code_validator

class CodeFactory:
    def __init__(self, lm_studio_url="http://localhost:1234"):
        self.lm_studio_url = lm_studio_url
        self.jobs = {}
        
    def create_job(self, config: Dict) -> str:
        job_id = str(uuid.uuid4())
        self.jobs[job_id] = {
            'id': job_id,
            'config': config,
            'status': 'pending',
            'progress': 0,
            'message': 'Job created',
            'results': [],
            'stats': {
                'total_lines': 0,
                'total_tokens': 0,
                'avg_quality': 0.0,
                'estimated_price': 0.0,
                'syntax_errors': 0,
                'runtime_errors': 0
            },
            'created_at': datetime.now().isoformat()
        }
        return job_id
    
    def get_job_status(self, job_id: str) -> Dict:
        return self.jobs.get(job_id, {'status': 'not_found'})
    
    async def generate_code(self, job_id: str):
        job = self.jobs[job_id]
        config = job['config']
        
        try:
            job['status'] = 'running'
            job['message'] = 'Building prompt...'
            job['progress'] = 5
            
            base_prompt = self._build_strong_prompt(config)
            variations = config['variations']
            results = []
            
            quality_threshold = config.get('qualityThreshold', 0.70)
            
            syntax_errors = 0
            runtime_errors = 0
            
            for i in range(variations):
                job['message'] = f'Generating variation {i+1}/{variations}...'
                job['progress'] = 10 + (i * 70 // variations)
                
                code = await self._generate_single_code(base_prompt, config, i)
                
                if code:
                    job['message'] = f'Validating variation {i+1}/{variations}...'
                    job['progress'] = 10 + (i * 70 // variations) + 10
                    
                    lines = len(code.split('\n'))
                    tokens = self._estimate_tokens(code)
                    quality, validation = self._check_quality_with_validation(code, config)
                    
                    # شمارش خطاها
                    if not validation['syntax_valid']:
                        syntax_errors += 1
                    if not validation['runs_without_error']:
                        runtime_errors += 1
                    
                    if quality >= quality_threshold:
                        results.append({
                            'content': code,
                            'lines': lines,
                            'tokens': tokens,
                            'quality': round(quality, 2),
                            'variation': i + 1,
                            'validation': validation
                        })
                
                await asyncio.sleep(0.1)
            
            # محاسبه آمار نهایی
            if results:
                total_lines = sum(r['lines'] for r in results)
                total_tokens = sum(r['tokens'] for r in results)
                avg_quality = sum(r['quality'] for r in results) / len(results)
                price = self._calculate_price(len(results), config['complexity'])
                
                job['stats'] = {
                    'total_lines': total_lines,
                    'total_tokens': total_tokens,
                    'avg_quality': round(avg_quality, 2),
                    'estimated_price': round(price, 4),
                    'syntax_errors': syntax_errors,
                    'runtime_errors': runtime_errors,
                    'success_rate': round((len(results) / variations) * 100, 1)
                }
            
            job['status'] = 'completed'
            job['progress'] = 100
            job['message'] = f'Generated {len(results)}/{variations} valid variations'
            job['results'] = results
            
        except Exception as e:
            job['status'] = 'failed'
            job['error'] = str(e)
            job['message'] = f'Error: {str(e)}'
    
    def _build_strong_prompt(self, config: Dict) -> str:
        min_lines = config['minLines']
        max_lines = config['maxLines']
        
        return f"""STRICT REQUIREMENTS - FOLLOW EXACTLY:

Language: {config['language']}
Type: {config['codeType']}
Topic: {config['topic']}
Complexity: {config['complexity']}

LINE COUNT REQUIREMENT: {min_lines} to {max_lines} lines

TO MEET LINE COUNT:
- Comprehensive docstrings (3-5 lines each function)
- Detailed inline comments
- Multiple helper functions
- Error handling (try-except blocks)
- Input validation
- Type hints
- Example usage in comments

MUST INCLUDE:
1. Complete working code
2. No syntax errors
3. Proper error handling
4. Clear documentation
5. Follow best practices for {config['language']}

Generate COMPLETE, FUNCTIONAL code:
"""
    
    async def _generate_single_code(self, base_prompt: str, config: Dict, variation: int) -> str:
        variations = [
            "Use iterative approach with detailed comments.",
            "Optimize for performance with benchmarking.",
            "Focus on readability with extensive documentation.",
            "Add comprehensive error handling and logging.",
            "Use functional programming style with examples."
        ]
        
        prompt = base_prompt
        if variation < len(variations):
            prompt += f"\n\nVARIATION: {variations[variation]}\n"
        
        try:
            response = requests.post(
                f"{self.lm_studio_url}/v1/chat/completions",
                json={
                    "messages": [
                        {"role": "system", "content": "You are an expert programmer. Generate COMPLETE, WORKING code that EXACTLY meets line count requirements."},
                        {"role": "user", "content": prompt}
                    ],
                    "max_tokens": 3000,
                    "temperature": 0.7 + (variation * 0.05)
                },
                timeout=90
            )
            
            if response.status_code == 200:
                data = response.json()
                code = data['choices'][0]['message']['content']
                return self._clean_code(code)
            return None
                
        except Exception as e:
            print(f"Generation error: {e}")
            return None
    
    def _clean_code(self, code: str) -> str:
        for lang in ['python', 'javascript', 'java', 'cpp', 'csharp', 'go', 'rust']:
            code = code.replace(f'`{lang}', '')
        code = code.replace('`', '')
        return code.strip()
    
    def _check_quality_with_validation(self, code: str, config: Dict) -> Tuple[float, Dict]:
        language = config['language']
        
        # اجرای واقعی کد
        validation = code_validator.validate_code(code, language)
        
        # 50% = اجرای واقعی (از validator)
        execution_score = validation['quality_score'] * 0.5
        
        # 30% = تعداد خطوط
        lines = code.split('\n')
        line_count = len(lines)
        min_lines = config['minLines']
        max_lines = config['maxLines']
        
        line_score = 0.0
        if min_lines <= line_count <= max_lines:
            line_score = 0.3
        elif line_count >= min_lines * 0.7:
            line_score = 0.15
        
        # 20% = ساختار و best practices
        structure_score = 0.0
        if 'def ' in code or 'function' in code:
            structure_score += 0.1
        if 'class ' in code:
            structure_score += 0.05
        if 'import' in code or 'from' in code:
            structure_score += 0.05
        
        total_score = execution_score + line_score + structure_score
        
        return min(total_score, 1.0), validation
    
    def _estimate_tokens(self, code: str) -> int:
        return len(code) // 4
    
    def _calculate_price(self, sample_count: int, complexity: str) -> float:
        prices = {
            'beginner': 2.0,
            'intermediate': 5.0,
            'advanced': 10.0,
            'expert': 20.0
        }
        price_per_1k = prices.get(complexity, 5.0)
        return (sample_count / 1000) * price_per_1k
    
    def create_download_package(self, job_id: str) -> BytesIO:
        job = self.jobs.get(job_id)
        if not job or job['status'] != 'completed':
            return None
        
        zip_buffer = BytesIO()
        with zipfile.ZipFile(zip_buffer, 'w', zipfile.ZIP_DEFLATED) as zip_file:
            for result in job['results']:
                filename = f"variation_{result['variation']}.{self._get_extension(job['config']['language'])}"
                zip_file.writestr(filename, result['content'])
            
            metadata = {
                'job_id': job_id,
                'config': job['config'],
                'stats': job['stats'],
                'generated_at': job['created_at']
            }
            zip_file.writestr('metadata.json', json.dumps(metadata, indent=2))
            
            # اضافه کردن README
            readme = f"""# Code Generation Report

Job ID: {job_id}
Generated: {job['created_at']}

## Configuration
- Language: {job['config']['language']}
- Type: {job['config']['codeType']}
- Topic: {job['config']['topic']}
- Complexity: {job['config']['complexity']}

## Statistics
- Total Lines: {job['stats']['total_lines']}
- Total Tokens: {job['stats']['total_tokens']}
- Average Quality: {job['stats']['avg_quality'] * 100}%
- Success Rate: {job['stats'].get('success_rate', 0)}%
- Estimated Value: 

## Quality Breakdown
- Syntax Errors: {job['stats'].get('syntax_errors', 0)}
- Runtime Errors: {job['stats'].get('runtime_errors', 0)}
- Valid Outputs: {len(job['results'])}/{job['config']['variations']}
"""
            zip_file.writestr('README.md', readme)
        
        zip_buffer.seek(0)
        return zip_buffer
    
    def _get_extension(self, language: str) -> str:
        extensions = {
            'python': 'py',
            'javascript': 'js',
            'java': 'java',
            'cpp': 'cpp',
            'csharp': 'cs',
            'go': 'go',
            'rust': 'rs'
        }
        return extensions.get(language, 'txt')

code_factory = CodeFactory()
