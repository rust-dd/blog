(() => {
  if (window.rdAdminNavigation) return;
  window.rdAdminNavigation = true;
  let dirty = false;
  let confirmation = null;

  const editor = document.querySelector('[data-admin-editor]');
  const status = document.querySelector('[data-admin-status]');

  function markDirty(event) {
    const field = event.target;
    if (!editor || !field || field.form !== editor || dirty) return;
    dirty = true;
    if (status) status.textContent = 'Unsaved changes';
  }

  function confirm(kind) {
    if (confirmation) return confirmation;
    const dialog = document.getElementById('admin-unsaved-dialog');
    if (!dialog) return Promise.resolve(true);
    const stay = document.getElementById('admin-unsaved-stay');
    const leave = document.getElementById('admin-unsaved-leave');
    leave.textContent = kind === 'signout' ? 'Sign out without saving' : 'Leave without saving';
    confirmation = new Promise(resolve => {
      const finish = accepted => {
        stay.removeEventListener('click', cancel);
        leave.removeEventListener('click', accept);
        dialog.removeEventListener('cancel', cancel);
        dialog.removeEventListener('close', cancel);
        dialog.close();
        confirmation = null;
        resolve(accepted);
      };
      const cancel = () => finish(false);
      const accept = () => finish(true);
      stay.addEventListener('click', cancel);
      leave.addEventListener('click', accept);
      dialog.addEventListener('cancel', cancel);
      dialog.addEventListener('close', cancel);
      dialog.showModal();
    });
    return confirmation;
  }

  document.addEventListener('input', markDirty, true);
  document.addEventListener('change', markDirty, true);

  window.addEventListener('beforeunload', event => {
    if (dirty) {
      event.preventDefault();
      event.returnValue = '';
    }
  });

  document.addEventListener('click', event => {
    const anchor = event.target.closest?.('a');
    if (!dirty || !anchor || anchor.target === '_blank' || anchor.hasAttribute('download')
        || event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    confirm('leave').then(accepted => {
      if (!accepted) return;
      dirty = false;
      location.href = anchor.href;
    });
  }, true);

  document.addEventListener('submit', event => {
    const form = event.target;
    if (form === editor || form.hasAttribute('data-admin-delete')) {
      dirty = false;
      return;
    }
    const kind = form.getAttribute('data-admin-leave');
    if (!dirty || !kind) return;
    event.preventDefault();
    confirm(kind).then(accepted => {
      if (!accepted) return;
      dirty = false;
      form.submit();
    });
  }, true);

  document.addEventListener('keydown', event => {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 's') {
      const button = document.getElementById('admin-save');
      if (button) {
        event.preventDefault();
        button.click();
      }
    }
  });
})();
