import { BtnProps } from '@/components/table';
import TableBtn from '@/components/table/tableBtn';
import { getIntl } from '@/utils';
import { FileTextOutlined } from '@ant-design/icons';
import {
  ProDescriptions,
  ProDescriptionsItemProps,
} from '@ant-design/pro-components';
import { useModel } from '@umijs/max';
import { List, Modal } from 'antd';
import { useState } from 'react';
import Secret from './secret';

const ClientView: React.FC<BtnProps> = (props) => {
  const intl = getIntl();
  const [isModalOpen, setIsModalOpen] = useState(false);
  const { setting } = useModel('setting');

  const columns: ProDescriptionsItemProps[] = [
    {
      title: intl.get('app.table.id'),
      dataIndex: 'id',
      copyable: true,
    },
    {
      title: intl.get('tables.name'),
      dataIndex: 'name',
      copyable: true,
    },
    {
      title: intl.get('tables.note'),
      dataIndex: 'note',
    },
    {
      title: intl.get('tables.secret'),
      dataIndex: 'secret',
      render: (_, r) => <Secret id={r.id} text={r.secret} readonly />,
    },
    {
      title: intl.get('tables.issuer'),
      span: 2,
      renderText: () => setting['base_url'],
      copyable: true,
    },
    {
      title: intl.get('tables.jwks_uri'),
      span: 2,
      renderText: () => `${setting['base_url']}/.well-known/jwks.json`,
      copyable: true,
    },
    {
      title: intl.get('tables.endpoint.authorize'),
      span: 2,
      renderText: () => `${setting['base_url']}/api/authorize`,
      copyable: true,
    },
    {
      title: intl.get('tables.endpoint.token'),
      span: 2,
      renderText: () => `${setting['base_url']}/api/token`,
      copyable: true,
    },
    {
      title: intl.get('tables.endpoint.user_info'),
      span: 2,
      renderText: () => `${setting['base_url']}/api/user_info`,
      copyable: true,
    },
    {
      title: intl.get('tables.redirect_uri'),
      valueType: 'formList',
      span: 2,
      render: (_, r) => {
        return (
          <List
            bordered
            size="small"
            style={{ width: '100%' }}
            dataSource={r.redirect_uri.map((item: any) => item.uri)}
            renderItem={(item: any) => <List.Item>{item}</List.Item>}
          />
        );
      },
    },
    {
      title: intl.get('tables.response_type'),
      dataIndex: 'response_type',
      valueType: 'checkbox',
      tooltip: intl.get('pages.client.response_type.tip'),
      span: 2,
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
      span: 2,
      renderText: (text) => (text.length === 0 ? ['-'] : text),
      valueEnum: {
        '-': { text: '-' },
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
      render: (text) => (
        <span>
          {text} {intl.get('pages.client.second')}
        </span>
      ),
    },
    {
      title: intl.get('tables.id_token_ttl'),
      dataIndex: 'id_token_ttl',
      valueType: 'digit',
      render: (text) => (
        <span>
          {text} {intl.get('pages.client.second')}
        </span>
      ),
    },
    {
      title: intl.get('tables.access_token_ttl'),
      dataIndex: 'access_token_ttl',
      valueType: 'digit',
      render: (text) => (
        <span>
          {text} {intl.get('pages.client.second')}
        </span>
      ),
    },
    {
      title: intl.get('tables.refresh_token_ttl'),
      dataIndex: 'refresh_token_ttl',
      valueType: 'digit',
      render: (text) => (
        <span>
          {text} {intl.get('pages.client.second')}
        </span>
      ),
    },
  ];

  return (
    <>
      <TableBtn
        icon={FileTextOutlined}
        tip={intl.get('pages.client.view.tip')}
        onClick={() => setIsModalOpen(true)}
      />
      <Modal
        title={intl.get(`pages.client.view.title`)}
        open={isModalOpen}
        footer={null}
        onCancel={() => {
          setIsModalOpen(false);
        }}
        width={850}
        destroyOnHidden
        maskClosable={false}
      >
        <ProDescriptions
          dataSource={props.initialValues}
          column={2}
          columns={columns}
        />
      </Modal>
    </>
  );
};

export default ClientView;
