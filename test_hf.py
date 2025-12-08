# test_hf.py
from huggingface_hub import model_info
import json

# تست با یه مدل معروف
model_name = "microsoft/phi-2"

print(f"Testing: {model_name}")
print("=" * 60)

info = model_info(model_name)

print("\nAll attributes:")
print(dir(info))

print("\n\nModel Info:")
print(f"ID: {info.id}")
print(f"Downloads: {getattr(info, 'downloads', 'NOT FOUND')}")
print(f"Likes: {getattr(info, 'likes', 'NOT FOUND')}")

print("\n\nSiblings (files):")
if hasattr(info, 'siblings'):
    for i, file in enumerate(info.siblings[:5]):  # فقط 5 تا اول
        print(f"\nFile {i+1}:")
        print(f"  Filename: {file.rfilename}")
        print(f"  Size: {getattr(file, 'size', 'NOT FOUND')}")
        print(f"  Attributes: {dir(file)}")

print("\n\nFull JSON:")
print(json.dumps(info.__dict__, indent=2, default=str))
