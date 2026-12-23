import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { TuiButton, TuiIcon } from '@taiga-ui/core';
import { ForwardedFile, MAX_MAIL_BYTES, OutgoingFile } from '../../core/desktop';
import { FileSizePipe } from '../file-size/file-size';

/** The files a mail carries, with what they weigh against Gmail's limit. */
@Component({
  selector: 'app-outgoing-files',
  imports: [FileSizePipe, TuiButton, TuiIcon],
  templateUrl: './outgoing-files.html',
  styleUrl: './outgoing-files.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class OutgoingFiles {
  readonly files = input.required<readonly OutgoingFile[]>();
  readonly forwarded = input.required<readonly ForwardedFile[]>();
  readonly removed = output<OutgoingFile>();
  readonly forwardRemoved = output<ForwardedFile>();

  protected readonly total = computed(
    () =>
      this.files().reduce((sum, file) => sum + file.sizeBytes, 0) +
      this.forwarded().reduce((sum, file) => sum + (file.sizeBytes ?? 0), 0),
  );
  protected readonly tooLarge = computed(() => this.total() > MAX_MAIL_BYTES);
}
