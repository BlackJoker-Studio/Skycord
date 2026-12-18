// TypeScript definitions for Skycord manifests (schema 1).
// Written by hand from sdk/rust (SDK 0.2.0); keep in sync with sdk/schemas.

export type LocalizedText = string | Record<string, string>;

export interface CommonManifest {
  schema: 1;
  /** Lowercase reverse-DNS id, e.g. `dev.yourname.my-theme`. `skycord.*` is reserved. */
  id: string;
  name: LocalizedText;
  /** Semantic version. */
  version: string;
  author: string;
  description?: LocalizedText;
  /** SPDX license expression. */
  license: string;
  minSkycord: string;
  homepage?: string;
}

export type TokenName =
  | 'color.background' | 'color.surface' | 'color.surfaceAlt' | 'color.sidebar' | 'color.titlebar'
  | 'color.titlebarText' | 'color.chatBackground'
  | 'color.text' | 'color.textMuted' | 'color.link' | 'color.accent' | 'color.accentText'
  | 'color.border' | 'color.selection' | 'color.bubbleIn' | 'color.bubbleInText' | 'color.bubbleOut'
  | 'color.bubbleOutText' | 'color.statusOnline' | 'color.statusIdle' | 'color.statusDnd'
  | 'color.statusOffline' | 'color.danger' | 'font.family' | 'font.size' | 'font.sizeSmall'
  | 'radius.avatar' | 'radius.bubble' | 'radius.control' | 'spacing.unit' | 'spacing.listRow'
  | 'animation.duration' | 'layout.hideServerBar'
  /** since SDK 0.2 – require minSkycord 0.2.0 */
  | 'layout.compact' | 'layout.showTimestamps' | 'layout.bubbles'
  /** since Skycord 0.2.0-alpha.3 – require minSkycord 0.2.0 */
  | 'effect.gradients';

export interface ThemeManifest extends CommonManifest {
  appearance: 'light' | 'dark';
  tokens?: Partial<Record<TokenName, string>>;
  stylesheet?: string;
  preview?: string;
  soundpack?: string;
  tagline?: LocalizedText;
}

export type Permission = 'settings' | 'styles' | 'sounds' | 'notifications' | 'read-messages' | 'network';

export type PluginSetting =
  | { key: string; label: LocalizedText; type: 'toggle'; default: boolean }
  | { key: string; label: LocalizedText; type: 'text'; default: string }
  | { key: string; label: LocalizedText; type: 'choice'; options: string[]; default: string };

export interface PluginManifest extends CommonManifest {
  /** Package-relative `.wasm` module. */
  entry: string;
  permissions?: Permission[];
  network?: string[];
  dependencies?: Record<string, string>;
  settings?: PluginSetting[];
}

export type SoundEvent =
  | 'call-incoming' | 'call-outgoing' | 'call-accepted' | 'call-ended' | 'message-received'
  | 'mention' | 'friend-online' | 'friend-offline' | 'connected' | 'disconnected' | 'startup'
  // since SDK 0.2 (needs minSkycord 0.2.0)
  | 'notification' | 'user-joined' | 'user-left';

export interface SoundpackManifest extends CommonManifest {
  sounds: Partial<Record<SoundEvent, string>>;
}
