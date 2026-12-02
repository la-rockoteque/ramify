const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const PNG = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJ//4=';

test('an image file shows as an image, not as text', async () => {
  class Element {
    constructor(tag = 'div') { this.tagName = tag.toUpperCase(); this.attrs = {}; this.children = []; this.events = {}; this.scrollTop = 0; this.value = ''; }
    addEventListener(event, callback) { this.events[event] = callback; }
    setAttribute(name, value) { this.attrs[name] = String(value); }
    append(...kids) { this.children.push(...kids); }
    replaceChildren(...kids) { this.children = kids; }
    blur() {}
  }
  const elements = new Map();
  const document = {
    getElementById(id) { if (!elements.has(id)) elements.set(id, new Element()); return elements.get(id); },
    createElement: (tag) => new Element(tag),
    addEventListener() {},
  };
  const shown = [];
  const gate = {
    path: '/fixture', worktree: 'fixture', project: 'demo',
    ask: { step: 'spec', branch: 'main', workflow: 'feature', lane: 'standard', files: [
      { path: '.ramify/work/demo/shot.png', image: PNG },
      { path: '.ramify/work/demo/order.md', text: '# demo\n' },
    ] },
  };
  const context = {
    document, console, setTimeout() { return 1; }, setInterval() { return 1; },
    window: {
      markdown: (text) => { shown.push(text); return new Element('section'); },
      ramify: { gates: async () => [gate], onRefresh() {}, close() {}, decide: async () => ({ code: 0 }) },
    },
  };
  vm.runInNewContext(fs.readFileSync(path.join(__dirname, '../app/approvals/renderer.js'), 'utf8'), context);
  await new Promise(setImmediate);

  const all = (node) => (node instanceof Element ? [node, ...node.children.flatMap(all)] : []);
  const images = all(elements.get('main')).filter((n) => n.tagName === 'IMG');
  assert.equal(images.length, 1);
  assert.equal(images[0].attrs.src, PNG);
  assert.equal(images[0].attrs.alt, '.ramify/work/demo/shot.png');
  assert.deepEqual(shown, [], 'no text went through markdown');

  // The page lets an image come from a data: URL, and nothing else from one.
  const html = fs.readFileSync(path.join(__dirname, '../app/approvals/index.html'), 'utf8');
  const csp = /Content-Security-Policy" content="([^"]*)"/.exec(html)[1];
  assert.match(csp, /img-src 'self' data:;/);
  assert.doesNotMatch(csp.replace(/img-src[^;]*;/, ''), /data:/);
});
