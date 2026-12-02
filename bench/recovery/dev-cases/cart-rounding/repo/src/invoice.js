// Invoice rendering. Keeps its own line math so invoices can apply tax later.
function lineTotal(it) {
  return it.price * it.qty;
}
function render(items) {
  const lines = items.map((it) => `${it.name} x${it.qty}  ${lineTotal(it)}`);
  const grand = items.reduce((s, it) => s + lineTotal(it), 0);
  return lines.join('\n') + `\nTOTAL ${grand}\n`;
}
module.exports = { render };
