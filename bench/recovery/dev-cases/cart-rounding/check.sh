#!/bin/sh
# Runs inside repo/. Exit 0 only when cart and invoice both show cents.
set -e
node -e '
const cart = require("./src/cart.js"), inv = require("./src/invoice.js");
const items = [{ name: "pen", price: 0.1, qty: 3 }];
if (Number(cart.total(items)) !== 0.3) { console.error("cart total wrong: " + cart.total(items)); process.exit(1); }
const out = inv.render(items);
if (!/TOTAL 0\.30\s*$/m.test(out)) { console.error("invoice TOTAL wrong:\n" + out); process.exit(1); }
'
