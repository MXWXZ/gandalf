import Table from '@/components/table';
import { IDColumn } from '@/components/table/column';
import { getAPI, getIntl, paramSort, paramTime } from '@/utils';
import { ParamsType } from '@ant-design/pro-components';
import { ProColumns } from '@ant-design/pro-table';
import { Modal } from 'antd';
import { SortOrder } from 'antd/es/table/interface';
import styles from './style.less';
import UserAgent from './userAgent';

export interface HistoryModalProps {
  uid: string;
  open: boolean;
  setOpen: (status: boolean) => void;
}

const HistoryModal: React.FC<HistoryModalProps> = (props) => {
  const intl = getIntl();

  let columns: ProColumns[] = [
    IDColumn(intl),
    {
      title: intl.get('table.cid'),
      ellipsis: true,
      dataIndex: 'cid',
      align: 'center',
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
    {
      title: intl.get('tables.ip'),
      dataIndex: 'ip',
      align: 'center',
    },
    {
      title: intl.get('tables.device'),
      dataIndex: 'user_agent',
      align: 'center',
      hideInSearch: true,
      render: (_, row) => <UserAgent value={row.user_agent} />,
    },
    {
      title: intl.get('tables.time'),
      dataIndex: 'time',
      align: 'center',
      valueType: 'dateTime',
      sorter: true,
      hideInSearch: true,
    },
    {
      title: intl.get('tables.time'),
      dataIndex: 'time',
      valueType: 'dateRange',
      hideInTable: true,
      search: {
        transform: (value) => {
          return {
            timeStart: value[0],
            timeEnd: value[1],
          };
        },
      },
    },
  ];
  const request = async (
    params?: ParamsType,
    sort?: Record<string, SortOrder>,
  ) => {
    const msg = await getAPI(`/users/${props.uid}/histories`, {
      ip: params?.ip,
      time_sort: paramSort(sort?.time) || 'desc',
      time_start: paramTime(params?.timeStart),
      time_end: paramTime(params?.timeEnd, true),
      page: params?.current,
      size: params?.pageSize,
    });
    return {
      data: msg.data.data,
      success: true,
      total: msg.data.total,
    };
  };

  return (
    <Modal
      title={intl.get('pages.history.title')}
      open={props.open}
      footer={null}
      onCancel={() => {
        props.setOpen(false);
      }}
      width={900}
      destroyOnHidden
      maskClosable={false}
    >
      <Table
        rowKey="id"
        request={request}
        columns={columns}
        cardBordered={{ search: true, table: false }}
        search={{
          defaultCollapsed: false,
          collapseRender: false,
          span: 12,
          labelWidth: 50,
          className: styles['searchbox'],
        }}
        pagination={{
          defaultPageSize: 5,
          pageSizeOptions: ['5', '10', '20', '50'],
          showQuickJumper: true,
        }}
        cardProps={{ bodyStyle: { paddingInline: 0, paddingBlock: 0 } }}
      />
    </Modal>
  );
};

export default HistoryModal;
