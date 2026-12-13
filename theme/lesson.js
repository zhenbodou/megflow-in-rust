// Offline controls only. The numerical decisions are compiled from teaching/widgets.rs.
(() => {
  function brightness(box, rust) {
    const sliders = [...box.querySelectorAll('input')];
    const values = box.querySelectorAll('output');
    const swatches = box.querySelectorAll('i');
    function draw() {
      const [l, r, threshold] = sliders.map(el => Number(el.value));
      sliders.forEach((el, i) => { values[i].value = el.value; });
      [l, r].forEach((v, i) => { swatches[i].style.background = 'rgb(' + [v,v,v].join(',') + ')'; });
      const mean = rust.average(l, r);
      const dark = rust.dark(mean, threshold);
      const odd = (l + r) % 2;
      box.querySelector('b').textContent = '（' + l + ' + ' + r + '）÷ 2 = ' + mean + (odd ? '.5，整数结果取 ' + mean : '');
      const comparison = dark ? ' 小于 ' : mean === threshold ? ' 等于 ' : ' 大于 ';
      box.querySelector('p').textContent = mean + comparison + threshold + (dark ? '，画面偏暗。' : '，按规则判为正常。');
    }
    sliders.forEach(el => el.addEventListener('input', draw));
    const presets = [[80,120,100], [99,100,100], [20,40,100]];
    box.querySelectorAll('button').forEach((btn, i) => btn.onclick = () => {
      sliders.forEach((el, j) => { el.value = presets[i][j]; });
      draw();
    });
    draw();
  }

  function queue(box, rust) {
    const buttons = box.querySelectorAll('button');
    const labels = box.querySelectorAll('b');
    let state = 0, taken = 0;
    function act(action) {
      const old = state;
      let note = '';
      if (action === 3) {
        state = taken = 0;
        note = '格子已清空，入口重新打开。';
      } else {
        state = rust.transition(old, action);
        if (action === 0) note = old & 1 ? '格子满了，第二次发送停在等待处。点“取一封”让它继续。' : '放进去了。进入队列和被取走是两件事。';
        if (action === 1) {
          if (old & 1) {
            taken++;
            note = old & 2 ? '取走一封后，等待中的发送完成，格子又满了。' : '取到了第 ' + taken + ' 封。';
          } else {
            note = old & 4 ? '入口已关，格子也空了。接收返回 None，可以下班。' : '现在读会等待。先试一次发送，再取信。';
          }
        }
        if (action === 2) note = state & 1 ? '关闭后仍能读出格子里的最后一封。' : '不会再来新信了，再读一次看看。';
      }
      labels[0].textContent = state & 4 ? '已关闭' : state & 2 ? '第 ' + (taken + 2) + ' 封在等' : '可以发送';
      labels[1].textContent = state & 1 ? '第 ' + (taken + 1) + ' 封' : '空';
      labels[2].textContent = taken + ' 封';
      buttons[0].disabled = buttons[2].disabled = Boolean(state & 6);
      box.querySelector('p').textContent = note;
    }
    buttons.forEach((btn, i) => btn.onclick = () => act(i));
  }

  function order(box, rust) {
    const buttons = [...box.querySelectorAll('button')];
    const labels = box.querySelectorAll('b');
    let received = 0;
    buttons.forEach((btn, i) => btn.onclick = () => {
      const before = rust.next_expected(received);
      received = i === 4 ? 0 : received | (1 << i);
      const next = rust.next_expected(received);
      const ids = [0, 1, 2, 3];
      ids.forEach(id => { buttons[id].disabled = Boolean(received & (1 << id)); });
      labels[0].textContent = next === 4 ? '全部到齐' : next;
      labels[1].textContent = ids.filter(id => id >= next && buttons[id].disabled).join('、') || '空';
      labels[2].textContent = ids.slice(0, next).join('、') || '暂无';
      const sent = next - before;
      box.querySelector('p').textContent = i === 4 ? '可以再试一种顺序。'
        : sent === 0 ? '还差 ' + next + ' 号，先把 ' + i + ' 号存好。'
        : '这次连续送出 ' + sent + ' 封。' + (next === 4 ? '最后的顺序仍是 0、1、2、3。' : '接着等 ' + next + ' 号。');
    });
  }

  const boxes = document.querySelectorAll('[data-practice]');
  if (!boxes.length) return;
  try {
    const binary = Uint8Array.from(atob(window.miniFlowLesson), c => c.charCodeAt(0));
    const rust = new WebAssembly.Instance(new WebAssembly.Module(binary)).exports;
    boxes.forEach(box => {
      ({ brightness, queue, order })[box.dataset.practice](box, rust);
      box.querySelector('[hidden]').hidden = false;
    });
  } catch {
    boxes.forEach(box => { box.querySelector('p').textContent = '此处的互动需要浏览器支持 WebAssembly。可以直接使用正文中的数字手算。'; });
  }
})();
