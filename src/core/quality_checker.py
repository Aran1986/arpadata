# src/core/quality_checker.py
import re
from typing import Dict, List

class QualityChecker:
    def __init__(self, threshold=0.80):
        self.threshold = threshold
    
    def check_sample(self, text: str, data_type: str = 'text') -> Dict:
        scores = {
            'length': self._check_length(text),
            'coherence': self._check_coherence(text),
            'no_errors': self._check_errors(text),
            'uniqueness': self._check_uniqueness(text)
        }
        
        overall = sum(scores.values()) / len(scores)
        
        return {
            'scores': scores,
            'overall': overall,
            'passed': overall >= self.threshold
        }
    
    def _check_length(self, text: str) -> float:
        words = len(text.split())
        if words < 10:
            return 0.3
        if words > 2000:
            return 0.5
        return 1.0
    
    def _check_coherence(self, text: str) -> float:
        sentences = text.split('.')
        if len(sentences) < 2:
            return 0.5
        return 0.9
    
    def _check_errors(self, text: str) -> float:
        error_patterns = ['error:', 'failed', 'cannot', 'unable to']
        for pattern in error_patterns:
            if pattern.lower() in text.lower():
                return 0.4
        return 1.0
    
    def _check_uniqueness(self, text: str) -> float:
        unique_words = len(set(text.split()))
        total_words = len(text.split())
        if total_words == 0:
            return 0.0
        ratio = unique_words / total_words
        return min(ratio * 2, 1.0)
