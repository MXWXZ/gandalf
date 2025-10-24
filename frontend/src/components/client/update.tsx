import { BtnProps } from '@/components/table';
import TableOp from '@/components/table/opBtn';
import TableBtn from '@/components/table/tableBtn';
import { checkAPI, getIntl, putAPI } from '@/utils';
import { EditOutlined } from '@ant-design/icons';
import { ParamsType } from '@ant-design/pro-provider';
import _ from 'lodash';
import { ClientColumns, convertParams } from './common';

const ClientUpdate: React.FC<BtnProps> = (props) => {
  const intl = getIntl();
  const handleUpdate = async (params: ParamsType) => {
    _.forEach(params, (v, k) => {
      if (_.isEqual(props.initialValues?.[k], v)) delete params[k];
    });

    return await checkAPI(
      putAPI(`/clients/${props.initialValues?.id}`, convertParams(params)),
    );
  };

  return (
    <TableOp
      trigger={
        <TableBtn
          key="update"
          icon={EditOutlined}
          tip={intl.get('app.op.update')}
        />
      }
      schemaProps={{
        onFinish: handleUpdate,
        columns: ClientColumns(intl, props.initialValues?.id),
        initialValues: props.initialValues,
        grid: true,
      }}
      modalProps={{
        afterClose: () => props.tableRef?.current?.reloadAndRest?.(),
      }}
      width={800}
      title={intl.get('pages.client.update.title')}
      changedSubmit={true}
    />
  );
};

export default ClientUpdate;
