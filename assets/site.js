(() => {
  document.addEventListener('keydown', event => {
    const target = event.target;
    if (event.metaKey || event.ctrlKey || event.altKey
        || (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable))) return;
    if (event.key === 's' || event.key === 'S' || event.key === '/') {
      const search = document.getElementById('search');
      if (search) {
        event.preventDefault();
        search.focus();
      }
    }
  });

  const counted = document.querySelector('[data-view-url]');
  if (counted && navigator.sendBeacon) navigator.sendBeacon(counted.dataset.viewUrl);
})();
