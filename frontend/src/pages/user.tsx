import confirm from '@/components/layout/modal';
import Table from '@/components/table';
import {
  CreatedAtColumn,
  IDColumn,
  SearchColumn,
  UpdatedAtColumn,
} from '@/components/table/column';
import TableDelete from '@/components/table/deleteBtn';
import TableNew from '@/components/table/newBtn';
import styles from '@/components/table/style.less';
import { UserColumns } from '@/components/user/common';
import UserHistory from '@/components/user/history';
import UserUpdate from '@/components/user/update';
import {
  checkAPI,
  deleleAPI,
  getAPI,
  getIntl,
  paramSort,
  paramTime,
  postAPI,
} from '@/utils';
import {
  ActionType,
  ParamsType,
  ProCard,
  ProColumns,
} from '@ant-design/pro-components';
import { FormattedMessage } from '@umijs/max';
import { Button } from 'antd';
import { SortOrder } from 'antd/es/table/interface';
import { Key, useRef, useState } from 'react';

const request = async (
  params?: ParamsType,
  sort?: Record<string, SortOrder>,
) => {
  const msg = await getAPI('/users', {
    text: params?.text,
    created_sort: paramSort(sort?.created_at) || 'desc',
    created_start: paramTime(params?.created_start),
    created_end: paramTime(params?.created_end, true),
    updated_sort: paramSort(sort?.updated_at) || 'desc',
    updated_start: paramTime(params?.updated_start),
    updated_end: paramTime(params?.updated_end, true),
    page: params?.current,
    size: params?.pageSize,
  });
  return {
    data: msg.data.data,
    success: true,
    total: msg.data.total,
  };
};

const User = () => {
  const intl = getIntl();
  const ref = useRef<ActionType>();
  const columns: ProColumns[] = [
    SearchColumn(intl),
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
    ...CreatedAtColumn(intl),
    ...UpdatedAtColumn(intl),
    {
      title: intl.get('app.op'),
      valueType: 'option',
      align: 'center',
      width: 120,
      className: styles.operation,
      render: (_, row) => {
        return [
          <UserUpdate
            key="update"
            tableRef={ref}
            initialValues={{
              ...row,
            }}
          />,
          <UserHistory key="history" uid={row.id} />,
          <TableDelete
            key="delete"
            tableRef={ref}
            url={`/users/${row.id}`}
            confirmTitle={intl.get('pages.user.delete.title', {
              username: row.username,
            })}
          />,
        ];
      },
    },
  ];
  const handleAdd = async (params: ParamsType) => {
    params['group'] = params['group']?.map((x: { value: string }) => x.value);
    if (await checkAPI(postAPI('/users', params))) {
      ref.current?.reloadAndRest?.();
      return true;
    }
    return false;
  };

  const handleDeleteSelected = async (keys: Key[]) => {
    confirm({
      title: intl.get('pages.user.delete.selected.title'),
      content: intl.get('app.confirm'),
      onOk() {
        return new Promise((resolve, reject) => {
          deleleAPI('/users', { id: keys }).then((rsp) => {
            if (rsp && rsp.code === 0) {
              ref.current?.reloadAndRest?.();
              resolve(rsp);
            } else {
              reject(rsp);
            }
          });
        });
      },
      intl: intl,
    });
  };

  const [selectedRowKeys, setSelectedRowKeys] = useState<Key[]>([]);
  const onSelectChange = (keys: Key[]) => {
    setSelectedRowKeys(keys);
  };
  const rowSelection = {
    selectedRowKeys,
    onChange: onSelectChange,
  };

  return (
    <ProCard bordered>
      <Table
        actionRef={ref}
        rowKey="id"
        rowSelection={rowSelection}
        tableAlertRender={false}
        request={request}
        columns={columns}
        action={[
          <TableNew
            key="add"
            width={500}
            title={intl.get('pages.user.add.title')}
            schemaProps={{
              onFinish: handleAdd,
              columns: UserColumns(intl, false),
            }}
          />,
          <Button
            key="delete"
            danger
            disabled={selectedRowKeys.length === 0}
            onClick={() => handleDeleteSelected(selectedRowKeys)}
          >
            <FormattedMessage id="app.op.delete" />
          </Button>,
        ]}
      />
    </ProCard>
  );
};

export default User;
