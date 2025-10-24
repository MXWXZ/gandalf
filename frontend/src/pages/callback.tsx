import { TOKEN_KEY } from '@/utils';
import { Navigate, useSearchParams } from '@umijs/max';

const CallbackPage = () => {
  const [searchParams, _] = useSearchParams();

  if (searchParams.get('error')) {
    return <Navigate to={`/error?${searchParams.toString()}`} />;
  } else {
    const state = sessionStorage.getItem('state');
    sessionStorage.removeItem('state');
    if (!state || state !== searchParams.get('state')) {
      localStorage.removeItem(TOKEN_KEY);
      return (
        <Navigate to="/error?error=access_denied&error_description=Access%20denied" />
      );
    } else {
      return <Navigate to="/dashboard" />;
    }
  }
};

export default CallbackPage;
