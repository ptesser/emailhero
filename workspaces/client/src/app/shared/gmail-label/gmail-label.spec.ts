import { TestBed } from '@angular/core/testing';
import { GmailLabel } from '../../core/desktop';
import { GmailLabelView } from './gmail-label';

function render(label: GmailLabel): HTMLElement {
  const fixture = TestBed.createComponent(GmailLabelView);
  fixture.componentRef.setInput('label', label);
  fixture.detectChanges();
  return fixture.nativeElement;
}

describe('GmailLabelView', () => {
  it('shows the name in the colours chosen in Gmail', () => {
    const element = render({ name: 'Clienti', background: '#285bac', text: '#ffffff' });

    expect(element.textContent).toContain('Clienti');
    expect(element.style.getPropertyValue('--label-background')).toBe('#285bac');
    expect(element.style.getPropertyValue('--label-text')).toBe('#ffffff');
    expect(element.classList).toContain('coloured');
  });

  it('makes the text readable where the colours of Gmail are not', () => {
    const element = render({ name: 'Fornitori', background: '#fad165', text: '#ffffff' });

    expect(element.style.getPropertyValue('--label-text')).toBe('#1b1f3b');
  });

  it('keeps the colours of the app when Gmail has none', () => {
    const element = render({ name: 'Viaggi', background: null, text: null });

    expect(element.style.getPropertyValue('--label-background')).toBe('');
    expect(element.classList).not.toContain('coloured');
  });

  it('dims the parents of a sublabel', () => {
    const element = render({ name: 'Clienti/Alfa/Ordini', background: null, text: null });

    expect(element.querySelector('.parent')?.textContent).toBe('Clienti/Alfa /');
    expect(element.querySelector('.name')?.textContent).toBe('Ordini');
    expect(
      render({ name: 'Viaggi', background: null, text: null }).querySelector('.parent'),
    ).toBeNull();
  });
});
