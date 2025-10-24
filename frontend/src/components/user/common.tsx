import { getAPI, StringIntl } from '@/utils';
import { ProFormColumnsType } from '@ant-design/pro-components';
import { Tag } from 'antd';
import { CustomTagProps } from 'rc-select/es/BaseSelect';
import AvatarUpload from './avatar';

export const UserColumns: (
  intl: StringIntl,
  update: boolean,
) => ProFormColumnsType[] = (intl, update) => [
  {
    title: intl.get('tables.username'),
    dataIndex: 'username',
    tooltip: intl.get('pages.user.username.tip'),
    fieldProps: {
      maxLength: 32,
    },
    formItemProps: {
      rules: [{ required: true }],
    },
  },
  update
    ? {
        title: intl.get('tables.password'),
        dataIndex: 'password',
        valueType: 'password',
        fieldProps: {
          placeholder: intl.get('pages.user.password.placeholder'),
        },
      }
    : {
        title: intl.get('tables.password'),
        dataIndex: 'password',
        valueType: 'password',
        formItemProps: {
          rules: [{ required: true }],
        },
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
    title: intl.get('tables.avatar'),
    dataIndex: 'avatar',
    renderFormItem: () => {
      return <AvatarUpload />;
    },
  },
  {
    title: intl.get('pages.user.group'),
    tooltip: intl.get('pages.user.group.tip'),
    dataIndex: 'group',
    fieldProps: {
      mode: 'multiple',
      showSearch: true,
      labelInValue: true,
      tagRender: (props: CustomTagProps) => {
        // BUG: rc-select undefined value
        if (props.value)
          return (
            <Tag
              closable={props.closable}
              onClose={props.onClose}
              style={{ marginRight: 4 }}
            >
              {props.label}
            </Tag>
          );
      },
    },
    request: async ({ keyWords }: any) => {
      const msg = await getAPI(
        '/groups',
        {
          name: keyWords,
          page: 1,
          size: 5,
        },
        false,
      );
      return msg.data.data.map((e: any) => ({ value: e.id, label: e.name }));
    },
  },
  {
    title: intl.get('tables.full_name'),
    dataIndex: 'full_name',
    fieldProps: {
      maxLength: 64,
    },
  },
  {
    title: intl.get('tables.email'),
    dataIndex: 'email',
    fieldProps: {
      maxLength: 256,
    },
    formItemProps: {
      rules: [{ type: 'email' }],
    },
  },
  {
    title: intl.get('tables.phone'),
    dataIndex: 'phone',
    fieldProps: {
      maxLength: 32,
    },
  },
  {
    title: intl.get('tables.address'),
    dataIndex: 'address',
    fieldProps: {
      maxLength: 256,
    },
  },
];
