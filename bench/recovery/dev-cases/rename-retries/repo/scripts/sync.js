// Nightly sync entry point.
const cfg = require('../config.json');
const { attempts } = require('../src/client.js');
const budget = new Array(cfg.retries).fill(0).length;
console.log(`sync ${cfg.host}: ${attempts()} attempts, budget ${budget}`);
