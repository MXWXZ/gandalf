import Table, { TableProps } from '@/components/table';
import { deleleAPI, getAPI, getIntl, postAPI } from '@/utils';
import { ParamsType } from '@ant-design/pro-components';
import { Flex, Transfer, TransferProps } from 'antd';
import { SortOrder } from 'antd/es/table/interface';
import { TransferItem } from 'antd/es/transfer';
import _ from 'lodash';
import { Key, useState } from 'react';

export interface ClientTransferProps<
  T,
  U extends ParamsType,
  ValueType = 'text',
> {
  leftUrl: string;
  rightUrl: string;
  leftParams?: object;
  rightParams?: object;
  transferProps?: TransferProps<TransferItem>;
  tableProps: TableProps<T, U, ValueType>;
}

const request = async (
  url: string,
  requestParams?: object,
  setter?: React.Dispatch<React.SetStateAction<any[]>>,
  params?: ParamsType,
  _sort?: Record<string, SortOrder>,
) => {
  const msg = await getAPI(url, {
    text: params?.text,
    page: params?.current,
    size: params?.pageSize,
    ...requestParams,
  });
  setter?.(msg.data.data);
  return {
    data: msg.data.data,
    success: true,
    total: msg.data.total,
  };
};

function ClientTransfer<
  T extends Record<string, any>,
  U extends ParamsType = ParamsType,
  ValueType = 'text',
>(props: ClientTransferProps<T, U, ValueType>) {
  const intl = getIntl();
  const [leftSelectedRowKeys, setLeftSelectedRowKeys] = useState<Key[]>([]);
  const [rightSelectedRowKeys, setRightSelectedRowKeys] = useState<Key[]>([]);
  const [leftParams, setLeftParams] = useState<ParamsType>({});
  const [rightParams, setRightParams] = useState<ParamsType>({});
  const [leftData, setLeftData] = useState<any[]>([]);
  const [rightData, setRightData] = useState<any[]>([]);
  const onChange = (keys: Key[]) => {
    let p;
    if (keys.length > rightData.length) {
      let diff: Key[] = [];
      keys.forEach((k: Key) => {
        if (!rightData.some((r: any) => r.id == k)) diff.push(k);
      });
      p = postAPI(props.rightUrl, { id: diff });
    } else {
      let diff: Key[] = [];
      rightData.forEach((k: any) => {
        if (!keys.includes(k.id)) diff.push(k.id);
      });
      p = deleleAPI(props.rightUrl, { id: diff });
    }
    setLeftSelectedRowKeys([]);
    setRightSelectedRowKeys([]);
    p.then(() => {
      request(props.leftUrl, props.leftParams, setLeftData, leftParams);
      request(props.rightUrl, props.rightParams, setRightData, rightParams);
    });
  };
  const onSearch = (direction: 'left' | 'right', value: string): void => {
    setLeftSelectedRowKeys([]);
    setRightSelectedRowKeys([]);
    if (direction === 'left') {
      let p = { ...leftParams, text: value };
      setLeftParams(p);
      request(props.leftUrl, props.leftParams, setLeftData, p);
    } else {
      let p = { ...rightParams, text: value };
      setRightParams(p);
      request(props.rightUrl, props.rightParams, setRightData, p);
    }
  };

  return (
    <Flex align="start" gap="middle" vertical>
      <Transfer
        titles={[intl.get('app.transfer.left'), intl.get('app.transfer.right')]}
        rowKey={(record) => record.id}
        onChange={onChange}
        filterOption={() => true}
        dataSource={leftData.concat(rightData)}
        targetKeys={rightData.map((r: any) => r.id)}
        style={{ width: '100%' }}
        onSearch={onSearch}
        showSelectAll={false}
        showSearch
        {...props.transferProps}
      >
        {({ direction, onItemSelect }) => {
          const url = direction === 'left' ? props.leftUrl : props.rightUrl;
          const requestParams =
            direction === 'left' ? props.leftParams : props.rightParams;

          const data = direction === 'left' ? leftData : rightData;
          const selectedRowKeys =
            direction === 'left' ? leftSelectedRowKeys : rightSelectedRowKeys;
          const setSelectedRowKeys =
            direction === 'left'
              ? setLeftSelectedRowKeys
              : setRightSelectedRowKeys;
          const setter = direction === 'left' ? setLeftData : setRightData;
          const onSelectChange = (keys: Key[]) => {
            data.forEach((r: any) => onItemSelect(r.id, keys.includes(r.id)));
            setSelectedRowKeys(keys);
          };
          const rowSelection = {
            selectedRowKeys: selectedRowKeys,
            onChange: onSelectChange,
          };

          return (
            <Table
              cardBordered={false}
              cardProps={false}
              bordered={false}
              headerTitle={false}
              rowKey={(record) => record.id}
              rowSelection={rowSelection}
              tableAlertRender={false}
              dataSource={data}
              request={(params, sort) => {
                if (direction === 'left')
                  setLeftParams({ text: leftParams.text, ...params });
                else setRightParams({ text: rightParams.text, ...params });
                return request(url, requestParams, setter, params, sort);
              }}
              search={false}
              toolBarRender={false}
              onRow={(r) => ({
                onClick: () => {
                  if (selectedRowKeys.includes(r.id)) {
                    onItemSelect(r.id, false);
                    setSelectedRowKeys(_.without(selectedRowKeys, r.id));
                  } else {
                    onItemSelect(r.id, true);
                    setSelectedRowKeys([...selectedRowKeys, r.id]);
                  }
                },
              })}
              {...props.tableProps}
            />
          );
        }}
      </Transfer>
    </Flex>
  );
}

export default ClientTransfer;
