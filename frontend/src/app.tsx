import { Claims, TOKEN_KEY, UserLevel } from '@/utils';
import { RequestConfig } from '@umijs/max';
import { message } from 'antd';
import 'antd/dist/reset.css';
import { jwtDecode } from 'jwt-decode';
import { stringify } from 'qs';

export interface GlobalState {
  signin: boolean;
  token?: Claims;
  level: UserLevel;
}

export const request: RequestConfig = {
  baseURL: '/api',
  timeout: 10000,
  paramsSerializer: function (params) {
    return stringify(params, { encodeValuesOnly: true });
  },
  errorConfig: {
    errorHandler: (error: any, opts: any) => {
      if (opts?.skipErrorHandler) throw error;
      if (error.response) {
        message.error(error.message);
        if (error.response.status === 403)
          setTimeout(() => {
            localStorage.removeItem(TOKEN_KEY);
            window.location.href = '/';
          }, 1000);
      } else {
        message.error('Unknown error');
      }
    },
  },
};

export async function getInitialState(): Promise<GlobalState> {
  try {
    let token = jwtDecode<Claims>(localStorage.getItem(TOKEN_KEY) || '');
    if (token.exp <= Date.now() / 1000) {
      localStorage.removeItem(TOKEN_KEY);
      throw new Error('Token expired');
    }
    return {
      signin: true,
      token: token,
      level: token.level,
    };
  } catch (_) {
    return {
      signin: false,
      token: undefined,
      level: UserLevel.Guest,
    };
  }
}
