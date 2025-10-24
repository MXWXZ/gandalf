import ClientTransfer from '@/components/layout/transfer';
import { BtnProps } from '@/components/table';
import { IDColumn } from '@/components/table/column';
import TableBtn from '@/components/table/tableBtn';
import { getIntl } from '@/utils';
import { UserOutlined } from '@ant-design/icons';
import { ProColumns } from '@ant-design/pro-components';
import { Modal } from 'antd';
import { useState } from 'react';

const GroupUser: React.FC<BtnProps> = (props) => {
  const [isModalOpen, setIsModalOpen] = useState(false);
  const intl = getIntl();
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

  return (
    <>
      <TableBtn
        icon={UserOutlined}
        tip={intl.get('pages.group.user.tip')}
        onClick={() => setIsModalOpen(true)}
      />
      <Modal
        title={intl.get('pages.group.user.title')}
        open={isModalOpen}
        footer={null}
        onCancel={() => {
          setIsModalOpen(false);
        }}
        width={1000}
        destroyOnHidden
        maskClosable={false}
      >
        <ClientTransfer
          leftUrl={`/groups/${props.initialValues?.id}/users`}
          leftParams={{ reverse: true }}
          rightUrl={`/groups/${props.initialValues?.id}/users`}
          tableProps={{ columns: userColumns }}
        />
      </Modal>
    </>
  );
};

export default GroupUser;
