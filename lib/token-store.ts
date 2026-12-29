import * as SecureStore from 'expo-secure-store';
import { Platform } from 'react-native';

const KEY = 'session';
const usesCookies = Platform.OS === 'web';

class TokenStore {
  private token: string | null | undefined;

  async read() {
    if (usesCookies) return null;
    if (this.token === undefined) this.token = await SecureStore.getItemAsync(KEY);
    return this.token;
  }

  async save(token: string | null) {
    this.token = token;
    if (usesCookies) return;
    if (token) await SecureStore.setItemAsync(KEY, token);
    else await SecureStore.deleteItemAsync(KEY);
  }
}

export const tokenStore = new TokenStore();
