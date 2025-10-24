import { Tooltip } from 'antd';

export interface TableBtnProps {
  icon: React.ElementType;
  tip: string;
  onClick?: (event: any) => void;
  color?: string;
  disabled?: boolean;
}

const TableBtn: React.FC<TableBtnProps> = (props) => {
  return (
    <Tooltip open={props.disabled ? false : undefined} title={props.tip}>
      <props.icon
        style={
          props.disabled
            ? undefined
            : { color: props.color ? props.color : '#1890ff' }
        }
        onClick={props.disabled ? undefined : props.onClick}
      />
    </Tooltip>
  );
};
export default TableBtn;
