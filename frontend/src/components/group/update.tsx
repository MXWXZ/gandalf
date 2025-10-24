import { BtnProps } from '@/components/table';
import TableOp from '@/components/table/opBtn';
import TableBtn from '@/components/table/tableBtn';
import { checkAPI, getIntl, putAPI } from '@/utils';
import { EditOutlined } from '@ant-design/icons';
import { ParamsType } from '@ant-design/pro-provider';
import _ from 'lodash';
import { GroupColumns } from './common';

const GroupUpdate: React.FC<BtnProps> = (props) => {
  const intl = getIntl();
  const handleUpdate = async (params: ParamsType) => {
    _.forEach(params, (v, k) => {
      if (_.isEqual(props.initialValues?.[k], v)) delete params[k];
    });
    if (await checkAPI(putAPI(`/groups/${props.initialValues?.id}`, params))) {
      props.tableRef?.current?.reloadAndRest?.();
      return true;
    }
    return false;
  };

  return (
    <TableOp
      title={intl.get('pages.group.update.title')}
      trigger={
        <TableBtn
          key="update"
          icon={EditOutlined}
          tip={intl.get('app.op.update')}
        />
      }
      schemaProps={{
        onFinish: handleUpdate,
        columns: GroupColumns(intl),
        initialValues: props.initialValues,
      }}
      width={500}
      changedSubmit={true}
    />
  );
};

export default GroupUpdate;
