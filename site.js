const button = document.querySelector('#copy');
const code = document.querySelector('#hello');
const message = document.querySelector('#copy-message');
let reset;
if (button && code && message) {
  button.hidden = false;
  button.addEventListener('click', async () => {
    clearTimeout(reset);
    try {
      await navigator.clipboard.writeText(code.textContent.trimEnd() + '\n');
      button.textContent = 'Copied';
      message.textContent = 'Copied to clipboard. Save it as hello.bas.';
    } catch {
      const selection = window.getSelection();
      if (selection) {
        const range = document.createRange();
        range.selectNodeContents(code);
        selection.removeAllRanges();
        selection.addRange(range);
      }
      message.textContent = 'Copy the selected code using your device’s Copy command.';
    }
    reset = setTimeout(() => { button.textContent = 'Copy code'; }, 2200);
  });
}
