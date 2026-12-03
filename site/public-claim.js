// Copy buttons on the licence claim page.
document.querySelectorAll('[data-copy]').forEach((btn) => {
  btn.addEventListener('click', async () => {
    const field = document.getElementById(btn.dataset.copy);
    if (!field) return;
    try {
      await navigator.clipboard.writeText(field.value);
      btn.textContent = 'Copied';
    } catch {
      field.select();
    }
  });
});
