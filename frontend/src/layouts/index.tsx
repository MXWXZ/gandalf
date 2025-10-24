import logo from '@/assets/logo.png';
import Footer from '@/components/footer';
import { checkPerm, getIntl, postAPI, TOKEN_KEY, UserLevel } from '@/utils';
import {
  AppstoreOutlined,
  DashboardOutlined,
  LogoutOutlined,
  UserOutlined,
} from '@ant-design/icons';
import { PageContainer, ProLayout } from '@ant-design/pro-components';
import {
  history,
  Navigate,
  Outlet,
  SelectLang,
  useAccess,
  useSelectedRoutes,
} from 'umi';
export default function Layout() {
  const intl = getIntl();
  const access = useAccess();
  let blacklist = ['index', '403', '404', 'callback', 'error'];
  const id = useSelectedRoutes().at(-1)?.route.id;
  if (blacklist.some((item) => id === item)) {
    return <Outlet />;
  }
  const route = {
    routes: [
      {
        path: '/dashboard',
        name: intl.get('menus.dashboard'),
        icon: <DashboardOutlined />,
      },
    ],
  };
  if (checkPerm(access, UserLevel.Admin))
    route.routes.push(
      {
        path: '/client',
        name: intl.get('menus.client'),
        icon: <AppstoreOutlined />,
      },
      {
        path: '/user',
        name: intl.get('menus.user'),
        icon: <UserOutlined />,
      },
      {
        path: '/group',
        name: intl.get('menus.group'),
        icon: <UserOutlined />,
      },
    );

  if (
    checkPerm(access, UserLevel.Admin) ||
    (checkPerm(access, UserLevel.User) && id === 'dashboard')
  )
    return (
      <ProLayout
        title="Gandalf"
        logo={logo}
        style={{
          height: '100vh',
        }}
        footerRender={() => <Footer />}
        route={route}
        menuItemRender={(item, dom) => (
          <div
            onClick={() => {
              history.push(item.path || '/dashboard');
            }}
          >
            {dom}
          </div>
        )}
        token={{
          header: {
            colorBgHeader: '#292f33',
            colorHeaderTitle: '#fff',
            colorTextMenu: '#dfdfdf',
            colorTextMenuSecondary: '#dfdfdf',
            colorTextMenuSelected: '#fff',
            colorBgMenuItemSelected: '#22272b',
            colorTextMenuActive: 'rgba(255,255,255,0.85)',
            colorTextRightActionsItem: '#dfdfdf',
          },
          colorTextAppListIconHover: '#fff',
          colorTextAppListIcon: '#dfdfdf',
          sider: {
            colorMenuBackground: '#fff',
            colorMenuItemDivider: '#dfdfdf',
            colorBgMenuItemHover: '#f6f6f6',
            colorTextMenu: '#595959',
            colorTextMenuSelected: '#242424',
            colorTextMenuActive: '#242424',
          },
        }}
        actionsRender={() => [
          <SelectLang style={{ padding: 0 }} reload={true} />,
          <LogoutOutlined
            onClick={() => {
              postAPI('/signout', {}).then((rsp) => {
                if (rsp && rsp.code === 0) {
                  localStorage.removeItem(TOKEN_KEY);
                  setTimeout(() => {
                    window.location.href = '/';
                  }, 1000);
                }
              });
            }}
          />,
        ]}
      >
        <PageContainer>
          <Outlet />
        </PageContainer>
      </ProLayout>
    );
  else return <Navigate to="/403" />;
}
