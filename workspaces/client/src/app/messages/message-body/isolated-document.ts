export interface IsolatedDocument {
  html: string;
  /** Images on the web, which the document does not load: they tell the sender who read and when. */
  blockedImages: boolean;
}

// The frame runs no script. This also stops whatever the message would load from the web.
const policy = "default-src 'none'; img-src data:; style-src 'unsafe-inline'";

/** A message as a page of its own for a sandboxed frame: no request leaves it, links open outside. */
export function isolatedDocument(html: string): IsolatedDocument {
  const page = new DOMParser().parseFromString(html, 'text/html');
  // hints such as dns-prefetch are requests that no policy stops
  page.querySelectorAll('link, meta, base, script').forEach((element) => element.remove());
  page.querySelectorAll('a, area, form').forEach((link) => link.setAttribute('target', '_blank'));
  const blockedImages = [...page.querySelectorAll('img')].some((image) =>
    /^\s*(https?:)?\/\//i.test(image.getAttribute('src') ?? ''),
  );
  return {
    html: `<!doctype html><meta http-equiv="Content-Security-Policy" content="${policy}"><style>:root{color-scheme:light;background:#fff;color:#000}body{font-family:system-ui,sans-serif;overflow-wrap:anywhere}img{max-width:100%}</style>${page.documentElement.outerHTML}`,
    blockedImages,
  };
}
