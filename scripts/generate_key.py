#!/usr/bin/env python3
"""
Script para gerar chave privada Ed25519 para o Ricardo Agent
"""
from cryptography.hazmat.primitives.asymmetric import ed25519
from cryptography.hazmat.backends import default_backend
import secrets

# Gerar chave privada Ed25519
private_key = ed25519.Ed25519PrivateKey.generate()

# Obter bytes da chave privada
private_bytes = private_key.private_bytes_raw()

# Converter para hex (64 caracteres)
private_hex = private_bytes.hex()

print("=" * 60)
print("Chave Privada Ed25519 Gerada")
print("=" * 60)
print(f"\nChave (hex): {private_hex}")
print(f"\nTamanho: {len(private_hex)} caracteres")
print("\nAdicione esta chave ao seu .env:")
print(f"APP_RICARDO__PRIVATE_KEY_HEX={private_hex}")
print("\n" + "=" * 60)
print("⚠️  IMPORTANTE: Guarde esta chave com segurança!")
print("   Ela é usada para assinar eventos no UBL.")
print("=" * 60)

