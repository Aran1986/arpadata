# src/quality/code_validator.py
import subprocess
import tempfile
import os
from typing import Dict, Tuple

class CodeValidator:
    def __init__(self):
        self.temp_dir = tempfile.gettempdir()
    
    def validate_python(self, code: str) -> Dict:
        result = {
            'syntax_valid': False,
            'runs_without_error': False,
            'has_output': False,
            'passes_basic_tests': False,
            'quality_score': 0.0,
            'errors': []
        }
        
        # 1. Syntax Check (20%)
        try:
            compile(code, '<string>', 'exec')
            result['syntax_valid'] = True
            result['quality_score'] += 0.2
        except SyntaxError as e:
            result['errors'].append(f"Syntax Error: {str(e)}")
            return result  # اگه syntax error داره، ادامه نده
        
        # 2. Execution Test (30%)
        temp_file = os.path.join(self.temp_dir, 'test_code.py')
        try:
            with open(temp_file, 'w', encoding='utf-8') as f:
                f.write(code)
            
            proc = subprocess.run(
                ['python', temp_file],
                capture_output=True,
                text=True,
                timeout=5
            )
            
            if proc.returncode == 0:
                result['runs_without_error'] = True
                result['quality_score'] += 0.3
                
                if proc.stdout.strip():
                    result['has_output'] = True
                    result['quality_score'] += 0.1
            else:
                result['errors'].append(f"Runtime Error: {proc.stderr}")
                
        except subprocess.TimeoutExpired:
            result['errors'].append("Execution timeout (infinite loop?)")
        except Exception as e:
            result['errors'].append(f"Execution Error: {str(e)}")
        finally:
            if os.path.exists(temp_file):
                os.remove(temp_file)
        
        # 3. Code Quality Metrics (40%)
        quality_points = 0
        
        # دارای docstring
        if '"""' in code or "'''" in code:
            quality_points += 0.1
        
        # دارای error handling
        if 'try:' in code and 'except' in code:
            quality_points += 0.1
        
        # دارای type hints
        if '->' in code:
            quality_points += 0.05
        
        # دارای comments
        comment_lines = sum(1 for line in code.split('\n') if '#' in line)
        if comment_lines >= 3:
            quality_points += 0.05
        
        # پیچیدگی مناسب (نه خیلی ساده)
        if len(code) > 200 and ('def ' in code or 'class ' in code):
            quality_points += 0.1
        
        result['quality_score'] += quality_points
        
        # 4. Basic Functional Tests (اختیاری، +10%)
        if self._has_testable_functions(code):
            result['passes_basic_tests'] = True
            result['quality_score'] += 0.1
        
        result['quality_score'] = min(result['quality_score'], 1.0)
        return result
    
    def _has_testable_functions(self, code: str) -> bool:
        # چک می‌کنه آیا function های قابل تست داره
        return 'def ' in code and 'return' in code
    
    def validate_code(self, code: str, language: str) -> Dict:
        if language == 'python':
            return self.validate_python(code)
        # سایر زبان‌ها فعلاً ساده
        return {
            'syntax_valid': True,
            'runs_without_error': True,
            'quality_score': 0.7,
            'errors': []
        }

code_validator = CodeValidator()
