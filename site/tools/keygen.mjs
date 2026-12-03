#!/usr/bin/env node
// Generate the Pagetree Ed25519 licence signing keypair.
// Usage:
//   node tools/keygen.mjs | secrets set PAGETREE_LICENCE_SIGNING_KEY
// The private key (PKCS8, base64) is written to stdout only; the public key (raw base64url) goes to stderr.
if (process.stdout.isTTY) {
  console.error('Refusing to print a private key to a terminal. Pipe stdout to your secret store.');
  process.exit(1);
}
const kp = await crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
const pub = Buffer.from(await crypto.subtle.exportKey('raw', kp.publicKey)).toString('base64url');
const priv = Buffer.from(await crypto.subtle.exportKey('pkcs8', kp.privateKey)).toString('base64');
console.error(`Public key: ${pub}`);
process.stdout.write(priv);
