/* Assemble the static GitHub Pages demo from the real panel assets.
 *
 * The panel files are copied unchanged except for asset paths, which
 * become relative so the site works under a project subpath, and two
 * extra tags that load the demo simulation. The Rust server never
 * serves this output, so the real panel behaviour cannot change.
 *
 * Usage: node demo/build-demo.mjs [output-dir]
 */
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const out = process.argv[2] || join(root, 'demo-dist');

rmSync(out, { recursive: true, force: true });
mkdirSync(join(out, 'assets', 'css'), { recursive: true });
mkdirSync(join(out, 'assets', 'js'), { recursive: true });

for (const name of ['tokens.css', 'glass.css', 'layout.css', 'motion.css']) {
  cpSync(join(root, 'assets', 'web', 'css', name), join(out, 'assets', 'css', name));
}
for (const name of ['i18n.js', 'prefs.js', 'api.js', 'store.js', 'components.js', 'main.js']) {
  cpSync(join(root, 'assets', 'web', 'js', name), join(out, 'assets', 'js', name));
}
cpSync(join(root, 'demo', 'demo.js'), join(out, 'assets', 'js', 'demo.js'));
cpSync(join(root, 'demo', 'demo.css'), join(out, 'assets', 'css', 'demo.css'));
cpSync(join(root, 'openapi.yaml'), join(out, 'openapi.yaml'));

let index = readFileSync(join(root, 'assets', 'web', 'index.html'), 'utf8');
index = index
  .replaceAll('href="/assets/', 'href="assets/')
  .replaceAll('src="/assets/', 'src="assets/')
  .replace('<title>Today Gmail</title>', '<title>TodayAI-Mail demo</title>')
  .replace(
    '<link rel="stylesheet" href="assets/css/motion.css">',
    '<link rel="stylesheet" href="assets/css/motion.css">\n  <link rel="stylesheet" href="assets/css/demo.css">',
  )
  .replace(
    '<script src="assets/js/api.js"></script>',
    '<script src="assets/js/demo.js"></script>\n  <script src="assets/js/api.js"></script>',
  );
writeFileSync(join(out, 'index.html'), index);

let docs = readFileSync(join(root, 'assets', 'web', 'docs.html'), 'utf8');
docs = docs.replace('url: "/openapi.yaml"', 'url: "openapi.yaml"');
writeFileSync(join(out, 'docs.html'), docs);

/* GitHub Pages would otherwise run the output through Jekyll. */
writeFileSync(join(out, '.nojekyll'), '');

console.log('demo site assembled in ' + out);
