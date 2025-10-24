import { getIntl } from '@/utils';
import { Helmet } from '@umijs/max';
import { Result } from 'antd';
import qs from 'qs';

const ErrorPage = () => {
  const intl = getIntl();
  let p = qs.parse(window.location.search, {
    ignoreQueryPrefix: true,
  });

  return (
    <>
      <Helmet>
        <title>{intl.get('titles.error')}</title>
      </Helmet>
      <Result
        status="500"
        title="Error"
        subTitle={`${p['error_description']}`}
      />
    </>
  );
};

export default ErrorPage;
