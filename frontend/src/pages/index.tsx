import Footer from '@/components/footer';
import ReCAPTCHA from '@/components/recaptcha';
import { getIntl, postAPI, TOKEN_KEY } from '@/utils';
import { LockOutlined, UserOutlined } from '@ant-design/icons';
import { LoginForm, ProFormCheckbox, ProFormText } from '@ant-design/pro-form';
import { Helmet, SelectLang, useModel, useSearchParams } from '@umijs/max';
import { Avatar, Card, Form, Tabs, Typography } from 'antd';
import cryptoRandomString from 'crypto-random-string';
import _ from 'lodash';
import { stringify } from 'qs';
import { useEffect, useState } from 'react';
import { FormattedMessage } from 'react-intl';
import Recaptcha from 'react-recaptcha';
import styles from './index.less';

const { Text } = Typography;

const handleAuthorize = (self_id: string, params: Record<string, any>) => {
  if (params.state === undefined) {
    params.state = cryptoRandomString({ length: 16, type: 'alphanumeric' });
    if (self_id === params.client_id)
      sessionStorage.setItem('state', params.state);
  }
  window.location.href = '/api/authorize?' + stringify(params);
};

const handleSubmit = async (
  self_id: string,
  params: Record<string, any>,
  values: Record<string, any>,
  recaptcha: Recaptcha | null,
) => {
  if (Object.keys(values).length === 0) handleAuthorize(self_id, params);
  else
    postAPI('/signin', values)
      .then((rsp) => {
        if (rsp && rsp.code === 0) {
          localStorage.setItem(TOKEN_KEY, rsp.data);
          setTimeout(() => {
            handleAuthorize(self_id, params);
          }, 1000);
        }
      })
      .finally(() => {
        recaptcha?.reset();
      });
};

const Login = () => {
  const intl = getIntl();
  const { setting } = useModel('setting');
  const { initialState } = useModel('@@initialState');
  let recaptcha: Recaptcha | null;
  const [searchParams, _setSearchParams] = useSearchParams();
  const [tabKey, setTabKey] = useState('other');
  const [avatar, setAvatar] = useState('');
  let params = {
    scope: searchParams.get('scope') || 'openid',
    response_type: searchParams.get('response_type') || 'self',
    client_id: searchParams.get('client_id') || setting['client_id'],
    redirect_uri: searchParams.get('redirect_uri') || '/callback',
    state: searchParams.get('state') || undefined,
    nonce: searchParams.get('nonce') || undefined,
    max_age: searchParams.get('max_age') || undefined,
  };

  useEffect(() => {
    if (params.max_age && Number(params.max_age) < 0) params.max_age = '0';
    if (!params.client_id) params.client_id = setting['client_id'];
    if (initialState?.signin) {
      if (
        !(
          params.max_age &&
          Number(params.max_age) + (initialState?.token?.iat ?? 0) <
            Math.floor(Date.now() / 1000)
        )
      ) {
        setAvatar(`/api/users/${initialState?.token?.id}/avatar`);
        setTabKey('current');
      }
    }
  }, []);

  const currentAccount = (
    <Card
      style={{ textAlign: 'center', marginBottom: 24 }}
      cover={<Avatar shape="square" size={128} src={avatar} />}
      styles={{
        cover: {
          justifyItems: 'center',
          margin: 24,
          marginBottom: 0,
        },
      }}
    >
      <Text strong>{initialState?.token?.name}</Text>
    </Card>
  );
  let required = tabKey == 'other' && true;
  const otherAccount = (
    <>
      <ProFormText
        name="username"
        fieldProps={{
          size: 'large',
          prefix: <UserOutlined />,
          maxLength: 32,
        }}
        placeholder={intl.get('pages.index.username')}
        rules={[
          {
            required: required,
            message: <FormattedMessage id="pages.index.username.required" />,
          },
        ]}
      />
      <ProFormText.Password
        name="password"
        fieldProps={{
          size: 'large',
          prefix: <LockOutlined />,
        }}
        placeholder={intl.get('pages.index.password')}
        rules={[
          {
            required: required,
            message: <FormattedMessage id="pages.index.password.required" />,
          },
        ]}
      />

      {!_.isEmpty(setting) && setting['recaptcha_enable'] === true && (
        <Form.Item
          name="g-recaptcha-response"
          rules={[
            {
              required: required,
              message: <FormattedMessage id="pages.index.captcha.required" />,
            },
          ]}
        >
          <ReCAPTCHA
            innerRef={(e) => (recaptcha = e)}
            url={setting['recaptcha_url']}
            sitekey={setting['recaptcha_sitekey']}
          />
        </Form.Item>
      )}

      <div style={{ marginBottom: 24 }}>
        <ProFormCheckbox noStyle name="remember">
          <FormattedMessage id="pages.index.rememberme" />
        </ProFormCheckbox>
      </div>
    </>
  );

  return (
    <div className={styles.container}>
      <Helmet>
        <title>{intl.get('titles.index')}</title>
      </Helmet>
      <div className={styles.lang} data-lang>
        <SelectLang reload={false} />
      </div>
      <div className={styles.content}>
        <LoginForm
          title="Gandalf"
          subTitle={intl.get('pages.index.subtitle')}
          initialValues={{
            autoLogin: true,
          }}
          onFinish={async (values) => {
            await handleSubmit(setting['client_id'], params, values, recaptcha);
          }}
        >
          {initialState?.signin &&
          !(
            params.max_age &&
            Number(params.max_age) + (initialState?.token?.iat ?? 0) <
              Math.floor(Date.now() / 1000)
          ) ? (
            <Tabs
              centered
              activeKey={tabKey}
              onChange={(key) => setTabKey(key)}
              items={[
                {
                  key: 'current',
                  label: intl.get('pages.index.current'),
                  children: currentAccount,
                },
                {
                  key: 'other',
                  label: intl.get('pages.index.other'),
                  children: otherAccount,
                },
              ]}
            />
          ) : (
            otherAccount
          )}
        </LoginForm>
      </div>
      <Footer />
    </div>
  );
};

export default Login;
