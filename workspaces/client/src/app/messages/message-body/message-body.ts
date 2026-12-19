import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { DomSanitizer } from '@angular/platform-browser';
import { isolatedDocument } from './isolated-document';

/** What a message says. Its HTML is not trusted: it lives in a frame without scripts or origin. */
@Component({
  selector: 'app-message-body',
  templateUrl: './message-body.html',
  styleUrl: './message-body.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MessageBody {
  private readonly sanitizer = inject(DomSanitizer);

  readonly html = input.required<string | null>();
  readonly text = input.required<string>();

  protected readonly page = computed(() => {
    const html = this.html();
    if (!html) {
      return null;
    }
    const page = isolatedDocument(html);
    return { ...page, html: this.sanitizer.bypassSecurityTrustHtml(page.html) };
  });
}
