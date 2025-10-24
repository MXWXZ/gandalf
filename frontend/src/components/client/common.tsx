import {
  arrayToEnum,
  ClientAuthorizationMap,
  ResponseTypeMap,
  StringIntl,
} from '@/utils';
import { ParamsType, ProFormColumnsType } from '@ant-design/pro-components';
import _ from 'lodash';
import Secret from './secret';

export const ClientColumns: (
  intl: StringIntl,
  id: string,
) => ProFormColumnsType[] = (intl, id) => [
  {
    title: intl.get('tables.name'),
    dataIndex: 'name',
    tooltip: intl.get('pages.client.name.tip'),
    fieldProps: {
      maxLength: 32,
    },
    formItemProps: {
      rules: [{ required: true }],
    },
  },
  {
    title: intl.get('tables.secret'),
    dataIndex: 'secret',
    readonly: true,
    hideInForm: id === '',
    render: (_, r) => <Secret id={id} text={r.value} />,
  },
  {
    title: intl.get('tables.note'),
    dataIndex: 'note',
    valueType: 'textarea',
    fieldProps: {
      showCount: true,
      maxLength: 256,
    },
  },
  {
    title: intl.get('tables.redirect_uri'),
    dataIndex: 'redirect_uri',
    valueType: 'formList',
    columns: [
      {
        width: '510px',
        dataIndex: 'uri',
      },
    ],
  },
  {
    title: intl.get('tables.response_type'),
    dataIndex: 'response_type',
    valueType: 'checkbox',
    tip: intl.get('pages.client.response_type.tip'),
    valueEnum: {
      code: { text: 'Code' },
      self: {
        text: 'Self',
      },
    },
  },
  {
    title: intl.get('tables.client_authorization'),
    dataIndex: 'client_authorization',
    valueType: 'checkbox',
    valueEnum: {
      client_secret_post: { text: 'client_secret_post' },
      client_secret_basic: {
        text: 'client_secret_basic',
      },
      none: { text: 'none' },
    },
  },
  {
    title: intl.get('tables.code_ttl'),
    dataIndex: 'code_ttl',
    valueType: 'digit',
    fieldProps: {
      min: 0,
      addonAfter: intl.get('pages.client.second'),
    },
    formItemProps: {
      labelCol: {
        span: 10,
      },
      rules: [{ required: true }],
    },
    colProps: {
      span: 12,
    },
  },
  {
    title: intl.get('tables.id_token_ttl'),
    dataIndex: 'id_token_ttl',
    valueType: 'digit',
    fieldProps: {
      min: 0,
      addonAfter: intl.get('pages.client.second'),
    },
    formItemProps: {
      labelCol: {
        span: 10,
      },
      rules: [{ required: true }],
    },
    colProps: {
      span: 12,
    },
  },
  {
    title: intl.get('tables.access_token_ttl'),
    dataIndex: 'access_token_ttl',
    valueType: 'digit',
    fieldProps: {
      min: 0,
      addonAfter: intl.get('pages.client.second'),
    },
    formItemProps: {
      labelCol: {
        span: 10,
      },
      rules: [{ required: true }],
    },
    colProps: {
      span: 12,
    },
  },
  {
    title: intl.get('tables.refresh_token_ttl'),
    dataIndex: 'refresh_token_ttl',
    valueType: 'digit',
    fieldProps: {
      min: 0,
      addonAfter: intl.get('pages.client.second'),
    },
    formItemProps: {
      labelCol: {
        span: 10,
      },
      rules: [{ required: true }],
    },
    colProps: {
      span: 12,
    },
  },
];

export function convertParams(params: ParamsType) {
  if (params['redirect_uri']) {
    params['redirect_uri'] = params['redirect_uri'].map((x: any) => x['uri']);
    params['redirect_uri'] = _.uniq(params['redirect_uri']);
  }
  if (params['response_type'])
    params['response_type'] = arrayToEnum(
      params['response_type'],
      ResponseTypeMap,
    );
  if (params['client_authorization'])
    params['client_authorization'] = arrayToEnum(
      params['client_authorization'],
      ClientAuthorizationMap,
    );
  return params;
}
