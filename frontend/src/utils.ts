import { getLocale, request, useIntl } from '@umijs/max';
import { message } from 'antd';
import { SortOrder } from 'antd/es/table/interface';
import { PrimitiveType } from 'intl-messageformat';
import moment from 'moment';
import { IntlShape } from 'react-intl';

export const AUTH_HEADER = 'Authorization';
export const TOKEN_KEY = 'TOKEN';

export enum UserLevel {
  Guest = 0,
  User = 1 << 2,
  Admin = 1 << 4,
}

export interface Claims {
  id: string;
  name: string;
  level: UserLevel;
  iss: string;
  iat: number;
  exp: number;
}

export const ResponseTypeMap = {
  code: 1,
  self: 1 << 4,
};

export const ClientAuthorizationMap = {
  client_secret_post: 1,
  client_secret_basic: 1 << 2,
  none: 1 << 8,
};

export function enumToArray(n: number, map: Object) {
  let r = [];
  for (const [key, value] of Object.entries(map)) {
    if (value & n) r.push(key);
  }
  return r;
}

export function arrayToEnum(n: Array<string>, map: Object) {
  let r = 0;
  for (const [key, value] of Object.entries(map)) {
    if (n.includes(key)) r |= value;
  }
  return r;
}

export function checkPerm(level: UserLevel, require: UserLevel) {
  return level >= require;
}

export class StringIntl {
  intl: IntlShape;
  constructor(intl: IntlShape) {
    this.intl = intl;
  }
  get(id: string, values?: Record<string, PrimitiveType>) {
    return this.intl.formatMessage(
      {
        id: id,
      },
      values,
    );
  }
}

export function getIntl() {
  return new StringIntl(useIntl());
}

export function api(
  method: string,
  url: string,
  params?: object,
  data?: any,
  headers?: any,
  showmsg: boolean = false,
) {
  let obj = {
    lang: getLocale(),
  };
  if (params === undefined) params = obj;
  else Object.assign(params, obj);
  let token = localStorage.getItem(TOKEN_KEY);
  if (token) {
    let obj = {
      [AUTH_HEADER]: 'Bearer ' + token,
    };
    if (headers === undefined) headers = obj;
    else Object.assign(headers, obj);
  }
  return request(url, {
    method: method,
    params: params,
    data: data,
    headers: headers,
  }).then((rsp) => {
    if (rsp) {
      if (showmsg) {
        if (rsp.code == 0) message.success(rsp.message);
        else message.error(rsp.message);
      }
      return rsp;
    }
  });
}

export function getAPI(url: string, params?: object, showmsg: boolean = false) {
  return api('GET', url, params, undefined, undefined, showmsg);
}

export function postAPI(url: string, data: any, showmsg: boolean = true) {
  return api('POST', url, undefined, data, undefined, showmsg);
}

export function putAPI(url: string, data: any, showmsg: boolean = true) {
  return api('PUT', url, undefined, data, undefined, showmsg);
}

export function deleleAPI(url: string, data: any, showmsg: boolean = true) {
  return api('DELETE', url, undefined, data, undefined, showmsg);
}

export async function checkAPI(ret: Promise<any>) {
  return await ret.then((rsp) => {
    return rsp && rsp.code === 0;
  });
}

export function paramSort(v?: SortOrder) {
  if (v === 'ascend') return 'asc';
  else if (v === 'descend') return 'desc';
  return undefined;
}

export function paramTime(v?: string, end?: boolean) {
  return moment(v || 0).valueOf() + (v && end ? 86400000 : 0) || undefined;
}

export const fileToBase64 = (file: File | undefined) =>
  new Promise((resolve: (value: string) => void, reject) => {
    if (file === undefined) {
      resolve('');
    } else {
      const reader = new FileReader();
      reader.readAsDataURL(file);
      reader.onload = () => {
        resolve(reader.result as string);
      };
      reader.onerror = (error) => reject(error);
    }
  });
