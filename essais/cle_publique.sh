#!/bin/sh
# Lit une clé privée PEM sur l'entrée et écrit sa clé publique (X puis Y en hexadécimal).
tr -d '\r' | openssl pkey -pubout -outform DER | tail -c 64 | od -An -v -tx1 | tr -d ' \n'
