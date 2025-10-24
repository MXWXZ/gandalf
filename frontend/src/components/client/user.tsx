import ClientTransfer from '@/components/layout/transfer';
import Table, { BtnProps } from '@/components/table';
import { IDColumn, SearchColumn } from '@/components/table/column';
import TableBtn from '@/components/table/tableBtn';
import { getAPI, getIntl } from '@/utils';
import { UserOutlined } from '@ant-design/icons';
import { ParamsType, ProColumns } from '@ant-design/pro-components';
import { Modal, Tabs, TabsProps } from 'antd';
import { SortOrder } from 'antd/es/table/interface';
import { useState } from 'react';

const request = async (
  id: string,
  params?: ParamsType,
  _sort?: Record<string, SortOrder>,
) => {
  const msg = await getAPI(`/clients/${id}/merged_users`, {
    text: params?.text,
    page: params?.current,
    size: params?.pageSize,
  });
  return {
    data: msg.data.data,
    success: true,
    total: msg.data.total,
  };
};

const ClientUser: React.FC<BtnProps> = (props) => {
  const intl = getIntl();
  const [isModalOpen, setIsModalOpen] = useState(false);
  const allColumns: ProColumns[] = [
    { ...SearchColumn(intl), colSize: 2 },
    IDColumn(intl),
    {
      title: intl.get('tables.avatar'),
      dataIndex: 'avatar',
      valueType: 'avatar',
      align: 'center',
      hideInSearch: true,
    },
    {
      title: intl.get('tables.username'),
      dataIndex: 'username',
      align: 'center',
      hideInSearch: true,
      ellipsis: true,
      onCell: () => {
        return {
          style: {
            maxWidth: 150,
          },
        };
      },
    },
    {
      title: intl.get('tables.note'),
      dataIndex: 'note',
      align: 'center',
      hideInSearch: true,
    },
    {
      title: intl.get('tables.origin'),
      ellipsis: true,
      dataIndex: 'origin',
      align: 'center',
      tip: intl.get('pages.client.origin.tip'),
      copyable: true,
      hideInSearch: true,
      onCell: () => {
        return {
          style: {
            minWidth: 150,
            maxWidth: 150,
          },
        };
      },
    },
  ];
  const userColumns: ProColumns[] = [
    IDColumn(intl),
    {
      title: intl.get('tables.username'),
      dataIndex: 'username',
      align: 'center',
      hideInSearch: true,
      ellipsis: true,
      onCell: () => {
        return {
          style: {
            maxWidth: 150,
          },
        };
      },
    },
    {
      title: intl.get('tables.note'),
      dataIndex: 'note',
      align: 'center',
      hideInSearch: true,
    },
  ];
  const groupColumns: ProColumns[] = [
    IDColumn(intl),
    {
      title: intl.get('tables.name'),
      dataIndex: 'name',
      align: 'center',
      hideInSearch: true,
      ellipsis: true,
      onCell: () => {
        return {
          style: {
            maxWidth: 150,
          },
        };
      },
    },
    {
      title: intl.get('tables.note'),
      dataIndex: 'note',
      align: 'center',
      hideInSearch: true,
    },
  ];
  const items: TabsProps['items'] = [
    {
      key: 'all',
      label: intl.get('pages.client.user.all'),
      children: (
        <Table
          rowKey="id"
          request={(param, sort) =>
            request(props.initialValues?.id, param, sort)
          }
          columns={allColumns}
        />
      ),
    },
    {
      key: 'user',
      label: intl.get('pages.client.user.user'),
      children: (
        <ClientTransfer
          leftUrl={`/clients/${props.initialValues?.id}/users`}
          leftParams={{ reverse: true }}
          rightUrl={`/clients/${props.initialValues?.id}/users`}
          tableProps={{ columns: userColumns }}
        />
      ),
    },
    {
      key: 'group',
      label: intl.get('pages.client.user.group'),
      children: (
        <ClientTransfer
          leftUrl={`/clients/${props.initialValues?.id}/groups`}
          leftParams={{ reverse: true }}
          rightUrl={`/clients/${props.initialValues?.id}/groups`}
          tableProps={{ columns: groupColumns }}
        />
      ),
    },
  ];

  return (
    <>
      <TableBtn
        icon={UserOutlined}
        tip={intl.get('pages.client.user.tip')}
        onClick={() => setIsModalOpen(true)}
      />
      <Modal
        title={intl.get(`pages.client.user.title`)}
        open={isModalOpen}
        footer={null}
        onCancel={() => {
          setIsModalOpen(false);
        }}
        width={1000}
        destroyOnHidden
        maskClosable={false}
      >
        <Tabs defaultActiveKey="all" items={items} destroyOnHidden />
      </Modal>
    </>
  );
};

export default ClientUser;
