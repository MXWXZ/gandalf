import HistoryModal from '@/components/history/modal';
import TableBtn from '@/components/table/tableBtn';
import { getIntl } from '@/utils';
import { HistoryOutlined } from '@ant-design/icons';
import { useState } from 'react';

export interface UserHistoryProps {
  uid: string;
}

const UserHistory: React.FC<UserHistoryProps> = (props) => {
  const [open, setOpen] = useState(false);
  const intl = getIntl();

  return (
    <>
      <TableBtn
        icon={HistoryOutlined}
        tip={intl.get('pages.history.tip')}
        onClick={() => setOpen(true)}
      />
      <HistoryModal uid={props.uid} open={open} setOpen={setOpen} />
    </>
  );
};

export default UserHistory;
