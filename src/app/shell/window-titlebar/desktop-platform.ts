export type DesktopPlatform = 'macos' | 'windows';

export function detectDesktopPlatform(userAgent = navigator.userAgent): DesktopPlatform {
  return /Macintosh|Mac OS X/i.test(userAgent) ? 'macos' : 'windows';
}
