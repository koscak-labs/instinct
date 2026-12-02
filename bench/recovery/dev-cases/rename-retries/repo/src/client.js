const cfg = require('../config.json');
function attempts() {
  return cfg.retries + 1;
}
module.exports = { attempts };
