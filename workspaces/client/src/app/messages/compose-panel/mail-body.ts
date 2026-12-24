import { DraftKind, MessageDetail } from '../../core/desktop';

const escapes: Record<string, string> = {
  '&': '&amp;',
  '<': '&lt;',
  '>': '&gt;',
  '"': '&quot;',
  "'": '&#39;',
};

export function escapeHtml(text: string): string {
  return text.replace(/[&<>"']/g, (character) => escapes[character]);
}

/** What the body of a message shows, without the head of its document. */
function bodyOf(message: MessageDetail): string {
  if (!message.html) {
    return `<p>${escapeHtml(message.text).replace(/\n/g, '<br>')}</p>`;
  }
  const page = new DOMParser().parseFromString(message.html, 'text/html');
  return page.body.innerHTML;
}

function sender(message: MessageDetail): string {
  return message.senderName
    ? `${message.senderName} <${message.senderAddress}>`
    : message.senderAddress;
}

/** The message answered or forwarded, as it goes under what the user wrote. */
export function quoteHtml(kind: DraftKind, message: MessageDetail | null, date: string): string {
  if (!message || kind === 'new') {
    return '';
  }
  const from = escapeHtml(sender(message));
  if (kind !== 'forward') {
    const header = $localize`:@@compose.quote-header:On ${date}:date:, ${from}:sender: wrote:`;
    return `<p>${header}</p><blockquote style="margin:0 0 0 0.8ex;border-left:1px solid #ccc;padding-left:1ex">${bodyOf(message)}</blockquote>`;
  }
  const to = escapeHtml(
    message.recipients
      .filter((recipient) => recipient.kind === 'to')
      .map((recipient) => recipient.name || recipient.address)
      .join(', '),
  );
  const lines = [
    `---------- ${$localize`:@@compose.forwarded:Forwarded message`} ----------`,
    `${$localize`:@@compose.forwarded-from:From:`} ${from}`,
    `${$localize`:@@compose.forwarded-date:Date:`} ${escapeHtml(date)}`,
    `${$localize`:@@compose.forwarded-subject:Subject:`} ${escapeHtml(message.subject)}`,
    `${$localize`:@@compose.forwarded-to:To:`} ${to}`,
  ];
  return `<p>${lines.join('<br>')}</p>${bodyOf(message)}`;
}

/** The body as the reader sees it: what the user wrote, the signature, the quoted message. */
export function mailBody(written: string, signature: string | null, quote: string): string {
  return [written, signature ? `<div class="signature">${signature}</div>` : '', quote]
    .filter(Boolean)
    .join('<br>');
}

/** The name of an address written as `Name <address>`, or the address alone. */
export function shortName(address: string): string {
  const named = /^\s*"?([^"<]*?)"?\s*<[^>]*>\s*$/.exec(address);
  return named?.[1] || address.replace(/^\s*<|>\s*$/g, '').trim();
}
