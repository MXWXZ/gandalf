import confirm from '@/components/layout/modal';
import { getAPI, getIntl, putAPI, StringIntl } from '@/utils';
import {
  EyeInvisibleOutlined,
  EyeOutlined,
  SyncOutlined,
} from '@ant-design/icons';
import { Space, Tooltip, Typography } from 'antd';
import { useState } from 'react';
const { Paragraph } = Typography;

export interface SecretProps {
  id: string;
  text: string;
  readonly?: boolean;
}

const update = (
  intl: StringIntl,
  id: string,
  setter: React.Dispatch<React.SetStateAction<string>>,
) => {
  confirm({
    title: intl.get('pages.client.secret.refresh.title'),
    content: intl.get('app.confirm'),
    onOk() {
      return new Promise((resolve, reject) => {
        putAPI(`/clients/${id}`, { secret: true }).then((rsp) => {
          if (rsp && rsp.code === 0) {
            getAPI(`/clients/${id}`).then((rsp) => {
              if (rsp && rsp.code === 0) {
                setter(rsp.data.secret);
              }
            });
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

const Secret: React.FC<SecretProps> = (props) => {
  const intl = getIntl();
  const [data, setData] = useState(props.text);
  const [visible, setVisible] = useState(false);
  return (
    <Space>
      <Paragraph style={{ marginBottom: 0 }} copyable={{ text: data }}>
        {visible ? data : '********************************'}
      </Paragraph>
      {visible ? (
        <EyeOutlined
          style={{ color: '#1677ff' }}
          onClick={() => setVisible(false)}
        />
      ) : (
        <EyeInvisibleOutlined
          style={{ color: '#1677ff' }}
          onClick={() => setVisible(true)}
        />
      )}
      {props.readonly ? (
        <></>
      ) : (
        <Tooltip title={intl.get('pages.client.secret.refresh.tip')}>
          <SyncOutlined
            style={{ color: '#1677ff' }}
            onClick={() => update(intl, props.id, setData)}
          />
        </Tooltip>
      )}
    </Space>
  );
};
export default Secret;
