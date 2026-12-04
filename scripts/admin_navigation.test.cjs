const { test } = require('node:test');
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const vm = require('node:vm');
const source = readFileSync(`${__dirname}/../assets/admin-navigation.js`, 'utf8');

function page() {
  const listeners = {};
  const on = (name, callback) => (listeners[name] ??= []).push(callback);
  const fire = (name, event) => (listeners[name] ?? []).forEach(callback => callback(event));
  const element = () => {
    const handlers = {};
    return {
      addEventListener(name, callback) { (handlers[name] ??= new Set()).add(callback); },
      removeEventListener(name, callback) { handlers[name]?.delete(callback); },
      fire(name) { [...(handlers[name] ?? [])].forEach(callback => callback()); },
      showModal() { this.open = true; },
      close() { this.open = false; this.fire('close'); },
    };
  };
  const dialog = element(), stay = element(), leave = element();
  const editor = { hasAttribute: () => false, getAttribute: () => null };
  const signout = {
    submitted: 0,
    hasAttribute: () => false,
    getAttribute: name => (name === 'data-admin-leave' ? 'signout' : null),
    submit() { this.submitted += 1; },
  };
  const status = { textContent: 'All changes saved' };
  const location = { href: '/admin/edit/1' };
  const byId = { 'admin-unsaved-dialog': dialog, 'admin-unsaved-stay': stay, 'admin-unsaved-leave': leave };
  const window = { addEventListener: on };
  const document = {
    addEventListener: on,
    getElementById: id => byId[id] ?? null,
    querySelector: selector => ({ '[data-admin-editor]': editor, '[data-admin-status]': status })[selector] ?? null,
  };
  vm.runInNewContext(source, { window, document, location, Promise });
  const event = extra => ({ prevented: false, preventDefault() { this.prevented = true; }, stopImmediatePropagation() {}, ...extra });
  const link = { href: '/admin', target: '', hasAttribute: () => false };
  const click = () => {
    const clicked = event({ target: { closest: () => link }, button: 0 });
    fire('click', clicked);
    return clicked;
  };
  return { fire, event, click, editor, signout, status, dialog, stay, leave, location };
}

const settle = () => new Promise(resolve => setImmediate(resolve));

test('editing a field of the editor form marks the page dirty', () => {
  const p = page();
  p.fire('input', { target: { form: {} } });
  assert.equal(p.status.textContent, 'All changes saved');
  p.fire('input', { target: { form: p.editor } });
  assert.equal(p.status.textContent, 'Unsaved changes');
});

test('leaving with unsaved edits waits for the dialog', async () => {
  const p = page();
  assert.equal(p.click().prevented, false);
  p.fire('input', { target: { form: p.editor } });
  assert.equal(p.click().prevented, true);
  assert.equal(p.dialog.open, true);
  p.stay.fire('click');
  await settle();
  assert.equal(p.location.href, '/admin/edit/1');
  p.click();
  p.leave.fire('click');
  await settle();
  assert.equal(p.location.href, '/admin');
});

test('saving clears the warning, signing out asks first', async () => {
  const p = page();
  p.fire('input', { target: { form: p.editor } });
  const signout = p.event({ target: p.signout });
  p.fire('submit', signout);
  assert.equal(signout.prevented, true);
  p.leave.fire('click');
  await settle();
  assert.equal(p.signout.submitted, 1);

  p.fire('input', { target: { form: p.editor } });
  const save = p.event({ target: p.editor });
  p.fire('submit', save);
  assert.equal(save.prevented, false);
  const beforeUnload = p.event({});
  p.fire('beforeunload', beforeUnload);
  assert.equal(beforeUnload.prevented, false);
});
