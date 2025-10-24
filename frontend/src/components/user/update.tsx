import { BtnProps } from '@/components/table';
import TableOp from '@/components/table/opBtn';
import TableBtn from '@/components/table/tableBtn';
import { checkAPI, getAPI, getIntl, putAPI } from '@/utils';
import { EditOutlined } from '@ant-design/icons';
import { ParamsType } from '@ant-design/pro-provider';
import _ from 'lodash';
import { UserColumns } from './common';

const UserUpdate: React.FC<BtnProps> = (props) => {
  const intl = getIntl();
  const handleUpdate = async (params: ParamsType) => {
    _.forEach(params, (v, k) => {
      if (_.isEqual(props.initialValues?.[k], v)) delete params[k];
    });
    params['group'] = params['group']?.map((x: { value: string }) => x.value);

    if (await checkAPI(putAPI(`/users/${props.initialValues?.id}`, params))) {
      props.tableRef?.current?.reloadAndRest?.();
      return true;
    }
    return false;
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
        request: async (_params: Record<string, any>, _props: any) => {
          let rsp = await getAPI(`/users/${props.initialValues?.id}/groups`);
          props.initialValues!.group = rsp.data.map((e: any) => ({
            value: e.id,
            label: e.name,
            key: e.id,
            title: e.name,
          }));
          props.initialValues!.password = '';
          return props.initialValues!;
        },
        onFinish: handleUpdate,
        columns: UserColumns(intl, true),
        initialValues: props.initialValues,
      }}
      width={500}
      title={intl.get('pages.user.update.title')}
      changedSubmit={true}
    />
  );
};

export default UserUpdate;
