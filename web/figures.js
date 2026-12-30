// Draws each picture on a page by itself with pdf.js. Runs in the browser on the open file.
import * as pdfjs from '/pdfjs/pdf.min.mjs';

pdfjs.GlobalWorkerOptions.workerSrc = '/pdfjs/pdf.worker.min.mjs';
const { OPS } = pdfjs;

const TINT = [230, 226, 214];
const PAINT = new Set([
  'stroke', 'closeStroke', 'fill', 'eoFill', 'fillStroke', 'eoFillStroke', 'closeFillStroke', 'closeEOFillStroke',
  'constructPath', 'rawFillPath', 'shadingFill', 'showText', 'showSpacedText', 'nextLineShowText', 'nextLineSetSpacingShowText',
  'paintImageXObject', 'paintImageXObjectRepeat', 'paintInlineImageXObject', 'paintInlineImageXObjectGroup',
  'paintImageMaskXObject', 'paintImageMaskXObjectGroup', 'paintImageMaskXObjectRepeat', 'paintSolidColorImageMask',
].map((n) => OPS[n]).filter((n) => n !== undefined));

/**
 * Which drawing operations belong to each marked-content id of the page's own stream, and which
 * every picture needs whoever drew them: the ones that clip or build a mask.
 */
function owners(list) {
  const own = new Map();
  const shared = new Set();
  const open = [];
  const groups = [];
  let form = 0;
  list.fnArray.forEach((fn, i) => {
    const args = list.argsArray[i];
    if (fn === OPS.paintFormXObjectBegin) form += 1;
    else if (fn === OPS.paintFormXObjectEnd) form -= 1;
    else if (fn === OPS.beginGroup) groups.push(Boolean(args && args[0] && args[0].smask));
    else if (fn === OPS.endGroup) groups.pop();
    else if (fn === OPS.beginMarkedContent) open.push(null);
    else if (fn === OPS.beginMarkedContentProps) {
      const id = args[1];
      open.push(form === 0 && Number.isInteger(id) ? id : null);
    } else if (fn === OPS.endMarkedContent) open.pop();
    if (!PAINT.has(fn)) return;
    const before = list.fnArray[i - 1];
    if (groups.includes(true) || before === OPS.clip || before === OPS.eoClip
      || (fn === OPS.constructPath && args[0] === OPS.endPath)) {
      shared.add(i);
      return;
    }
    for (const id of open) {
      if (id === null) continue;
      if (!own.has(id)) own.set(id, new Set());
      own.get(id).add(i);
    }
  });
  return { own, shared, paints: (i) => PAINT.has(list.fnArray[i]) };
}

function bounds(ops, boxes) {
  const b = [1, 1, 0, 0];
  for (const i of ops) {
    if (i >= boxes.length || boxes.isEmpty(i)) continue;
    b[0] = Math.min(b[0], boxes.minX(i));
    b[1] = Math.min(b[1], boxes.minY(i));
    b[2] = Math.max(b[2], boxes.maxX(i));
    b[3] = Math.max(b[3], boxes.maxY(i));
  }
  return b[2] > b[0] && b[3] > b[1] ? b : null;
}

/** True when a picture left the tint untouched: it is transparent, clipped away or empty. */
function untouched(canvas) {
  const { data } = canvas.getContext('2d').getImageData(0, 0, canvas.width, canvas.height);
  for (let i = 4; i < data.length; i += 4) {
    if (data[i] !== data[0] || data[i + 1] !== data[1] || data[i + 2] !== data[2]) return false;
  }
  return Math.abs(data[0] - TINT[0]) + Math.abs(data[1] - TINT[1]) + Math.abs(data[2] - TINT[2]) < 4;
}

/**
 * Open a PDF. `draw(page, wanted)` takes one list of marked-content ids for each picture and gives
 * back a canvas for each, `'invisible'` when nothing of it shows, or null when it can't be found.
 */
export async function open(data) {
  const task = pdfjs.getDocument({
    data,
    cMapUrl: '/pdfjs/cmaps/',
    standardFontDataUrl: '/pdfjs/standard_fonts/',
    wasmUrl: '/pdfjs/wasm/',
    verbosity: 0,
  });
  const pdf = await task.promise;
  let queue = Promise.resolve();

  async function draw(number, wanted) {
    const page = await pdf.getPage(number);
    const size = page.getViewport({ scale: 1 });
    const paint = async (scale, box, filter, extra) => {
      const canvas = document.createElement('canvas');
      canvas.width = Math.max(1, Math.round((box[2] - box[0]) * size.width * scale));
      canvas.height = Math.max(1, Math.round((box[3] - box[1]) * size.height * scale));
      await page.render({
        canvas,
        viewport: page.getViewport({
          scale,
          offsetX: -box[0] * size.width * scale,
          offsetY: -box[1] * size.height * scale,
        }),
        annotationMode: pdfjs.AnnotationMode.DISABLE,
        operationsFilter: filter,
        ...extra,
      }).promise;
      return canvas;
    };

    let list = null;
    const whole = await paint(800 / Math.max(size.width, size.height), [0, 0, 1, 1],
      (i, l) => { list = l; return true; }, { recordOperations: true });
    whole.width = 0;
    const images = wanted.map(() => null);
    if (list && page.recordedBBoxes) {
      const { own, shared, paints } = owners(list);
      for (const [n, ids] of wanted.entries()) {
        const ops = new Set(ids.flatMap((id) => [...(own.get(id) || [])]));
        const box = bounds(ops, page.recordedBBoxes);
        if (!box) continue;
        const w = (box[2] - box[0]) * size.width;
        const h = (box[3] - box[1]) * size.height;
        // Only this picture's own drawing: a panel behind the text appears without the text. The
        // tint lets a white picture show.
        const image = await paint(Math.min(4, 480 / w, 320 / h), box,
          (i) => !paints(i) || ops.has(i) || shared.has(i), { background: `rgb(${TINT.join(' ')})` });
        images[n] = untouched(image) ? 'invisible' : image;
      }
    }
    page.cleanup();
    return images;
  }

  return {
    // One page at a time keeps a long report within a phone's memory.
    draw(number, wanted) {
      const next = queue.then(() => draw(number, wanted));
      queue = next.catch(() => {});
      return next;
    },
    close: () => task.destroy(),
  };
}
