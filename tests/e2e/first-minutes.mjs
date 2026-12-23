// A stranger's first two minutes, with the worst network: the sign-in server,
// the leaderboard and the web fonts never answer. The lobby must still open,
// PLAY must be on screen at every size, one thumb must be enough, the death
// screen must not wait, and turning the phone or restarting must not break it.
import { launch, check, OUT, URL0 } from './lib.mjs';

const log = [];
const browser = await launch();
const onScreen = (p, sel) => p.evaluate((s) => {
  const el = document.querySelector(s);
  const r = el.getBoundingClientRect();
  const hit = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
  return r.top >= 0 && r.bottom <= innerHeight && !!hit?.closest(s);
}, sel);
async function visit(w, h, touch) {
  const ctx = await browser.newContext({ viewport: { width: w, height: h }, isMobile: touch, hasTouch: touch });
  const here = new URL(URL0).origin;
  await ctx.route((u) => u.origin !== here, () => {}); // nothing outside ever answers
  const p = await ctx.newPage();
  p.on('pageerror', (e) => log.push(`${w}x${h} pageerror: ${e.message}`));
  await p.goto(URL0, { waitUntil: 'commit' });
  await p.waitForFunction(() => document.getElementById('loader')?.classList.contains('hide'), null, { timeout: 20000 });
  await p.waitForTimeout(600);
  return p;
}
try {
  await Promise.all([[390, 844, true], [360, 640, true], [844, 390, true], [820, 1180, true], [320, 480, true], [1366, 650, false]].map(async ([w, h, t]) => {
    const p = await visit(w, h, t);
    check(await onScreen(p, '#play'), `${w}x${h}: the lobby opens with no network and PLAY is on screen`);
    await p.context().close();
  }));

  const p = await visit(390, 844, true);
  await p.tap('#play');
  await p.waitForFunction(() => window.UHUI.state() === 'playing', null, { timeout: 5000 });
  const cdp = await p.context().newCDPSession(p);
  const touch = (type, x, y) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: type === 'touchEnd' ? [] : [{ x, y, id: 1 }] });
  // the pause screen reports the run; the tutorial moves on once we've walked
  await touch('touchStart', 300, 500);
  for (let i = 1; i <= 25; i++) { await touch('touchMove', 300, 500 - Math.min(60, i * 6)); await p.waitForTimeout(80); }
  await p.screenshot({ path: `${OUT}/first-minutes-one-thumb.png` });
  await touch('touchEnd');

  // turn the phone and back, mid-run
  for (const [w, h] of [[844, 390], [320, 480], [390, 844]]) { await p.setViewportSize({ width: w, height: h }); await p.waitForTimeout(400); }
  check(await p.evaluate(() => window.UHUI.state()) === 'playing', 'turning the phone keeps the run going');

  for (let run = 1; run <= 3; run++) {
    await p.evaluate(() => { for (const c of ['boss=1', 'kinds', 'elites']) window.UHUI.send('dev|' + c); });
    for (let i = 0; i < 200 && !(await p.evaluate(() => document.getElementById('gameover').classList.contains('show'))); i++) {
      if (await p.evaluate(() => document.body.classList.contains('levelup'))) await p.evaluate(() => window.UHUI.send('act|pick1'));
      if (i % 25 === 24) await p.evaluate(() => window.UHUI.send('dev|kinds'));
      await p.waitForTimeout(150);
    }
    check(await onScreen(p, '#again'), `run ${run}: the death screen shows with no network, PLAY AGAIN on screen`);
    check(!/WORLD RECORD/.test(await p.textContent('#record')), 'and claims no world record it could not check');
    if (run === 1) await p.screenshot({ path: `${OUT}/first-minutes-dead.png` });
    await p.tap('#again');
    await p.waitForFunction(() => window.UHUI.state() === 'playing' && !document.getElementById('gameover').classList.contains('show'), null, { timeout: 3000 });
  }
  check(!log.some((l) => l.includes('pageerror')), 'no page errors or panics');
} finally {
  console.log(log.join('\n') || 'no page errors');
  await browser.close();
}
