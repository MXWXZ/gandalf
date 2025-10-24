import ModalSchema, { ModalSchemaProps } from '@/components/layout/modalSchema';
import { ReactElement } from 'react';

export interface TableOpProps {
  disabled?: boolean;
  rollback?: ReactElement<any, any>;
}

const TableOp: React.FC<TableOpProps & ModalSchemaProps> = (props) => {
  if (props.disabled) return props.rollback ? props.rollback : <></>;
  else
    return (
      <ModalSchema
        title={props.title}
        trigger={props.trigger}
        width={props.width}
        modalProps={{ centered: true, ...props.modalProps }}
        /* @ts-ignore */
        schemaProps={{
          layout: 'horizontal',
          autoFocusFirstInput: true,
          labelCol: { span: 6 },
          ...props.schemaProps,
        }}
        changedSubmit={props.changedSubmit}
      />
    );
};
export default TableOp;
