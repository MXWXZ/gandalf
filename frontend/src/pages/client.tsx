import { ClientColumns, convertParams } from '@/components/client/common';
import ClientUpdate from '@/components/client/update';
import ClientUser from '@/components/client/user';
import ClientView from '@/components/client/view';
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
import {
  checkAPI,
  ClientAuthorizationMap,
  deleleAPI,
  enumToArray,
  getAPI,
  getIntl,
  paramSort,
  paramTime,
  postAPI,
  ResponseTypeMap,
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
import _ from 'lodash';
import { Key, useRef, useState } from 'react';

const request = async (
  params?: ParamsType,
  sort?: Record<string, SortOrder>,
) => {
  const msg = await getAPI('/clients', {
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
    ...CreatedAtColumn(intl),
    ...UpdatedAtColumn(intl),
    {
      title: intl.get('app.op'),
      valueType: 'option',
      align: 'center',
      width: 120,
      className: styles.operation,
      render: (__, row) => {
        let r = _.cloneDeep(row);
        r.redirect_uri = r.redirect_uri.map((u: string) => ({ uri: u }));
        r.response_type = enumToArray(r.response_type, ResponseTypeMap);
        r.client_authorization = enumToArray(
          r.client_authorization,
          ClientAuthorizationMap,
        );
        return [
          <ClientView
            key="view"
            tableRef={ref}
            initialValues={{
              ...r,
            }}
          />,
          <ClientUpdate
            key="update"
            tableRef={ref}
            initialValues={{
              ...r,
            }}
          />,
          <ClientUser
            key="user"
            tableRef={ref}
            initialValues={{
              ...r,
            }}
          />,
          <TableDelete
            key="delete"
            tableRef={ref}
            url={`/clients/${row.id}`}
            confirmTitle={intl.get('pages.client.delete.title', {
              name: row.name,
            })}
          />,
        ];
      },
    },
  ];

  const [selectedRowKeys, setSelectedRowKeys] = useState<Key[]>([]);
  const onSelectChange = (keys: Key[]) => {
    setSelectedRowKeys(keys);
  };
  const rowSelection = {
    selectedRowKeys,
    onChange: onSelectChange,
  };

  const handleAdd = async (params: ParamsType) => {
    params = convertParams(params);
    if (await checkAPI(postAPI('/clients', params))) {
      ref.current?.reloadAndRest?.();
      return true;
    }
    return false;
  };

  const handleDeleteSelected = async (keys: Key[]) => {
    confirm({
      title: intl.get('pages.client.delete.selected.title'),
      content: intl.get('app.confirm'),
      onOk() {
        return new Promise((resolve, reject) => {
          deleleAPI('/clients', { id: keys }).then((rsp) => {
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
            width={800}
            title={intl.get('pages.client.add.title')}
            schemaProps={{
              onFinish: handleAdd,
              columns: ClientColumns(intl, ''),
              grid: true,
              initialValues: {
                code_ttl: 600,
                id_token_ttl: 1209600,
                refresh_token_ttl: 2592000,
                access_token_ttl: 1209600,
              },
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
