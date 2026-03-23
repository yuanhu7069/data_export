import React, { useState, useEffect } from 'react';
import { Layout as AntLayout, Typography, Button, Menu } from 'antd';
import { SettingOutlined, DatabaseOutlined } from '@ant-design/icons';
import { SettingsModal } from '../Settings';
import { DataSourceManager } from '../DataSource';
import { useConfigStore } from '../../stores/configStore';

const { Header, Content } = AntLayout;
const { Title } = Typography;

const Layout: React.FC = () => {
  const [settingsVisible, setSettingsVisible] = useState(false);
  const [selectedMenu, setSelectedMenu] = useState('datasource');
  const { appSettings, loadSettings } = useConfigStore();

  // Get text color based on theme
  const getTextColor = () => {
    return appSettings?.theme === 'dark' ? '#fff' : '#333';
  };

  // Get background color based on theme
  const getHeaderBgColor = () => {
    return appSettings?.theme === 'dark' ? '#001529' : '#fff';
  };

  // Get content background color based on theme
  const getContentBgColor = () => {
    return appSettings?.theme === 'dark' ? '#f0f2f5' : '#f0f2f5';
  };

  useEffect(() => {
    // Load settings and apply theme on mount
    loadSettings().then(() => {
      if (appSettings) {
        document.documentElement.setAttribute('data-theme', appSettings.theme);
      }
    });
  }, [loadSettings, appSettings]);

  const renderContent = () => {
    switch (selectedMenu) {
      case 'datasource':
        return <DataSourceManager />;
      default:
        return <DataSourceManager />;
    }
  };

  return (
    <AntLayout style={{ minHeight: '100vh' }}>
      <Header
        style={{
          display: 'flex',
          justifyContent: 'space-between',
          alignItems: 'center',
          padding: '0 20px',
          background: getHeaderBgColor(),
        }}
      >
        <Title
          level={3}
          style={{ color: getTextColor(), margin: 0, lineHeight: '64px' }}
        >
          数据导出工具
        </Title>
        <Button
          type="text"
          icon={<SettingOutlined />}
          onClick={() => setSettingsVisible(true)}
          style={{ color: getTextColor() }}
        >
          设置
        </Button>
      </Header>
      <AntLayout>
        <Menu
          mode="inline"
          selectedKeys={[selectedMenu]}
          onClick={({ key }) => setSelectedMenu(key)}
          style={{ height: '100%', borderRight: 0 }}
          items={[
            {
              key: 'datasource',
              icon: <DatabaseOutlined />,
              label: '数据源管理',
            },
          ]}
        />
        <Content style={{ padding: '20px', background: getContentBgColor() }}>
          {renderContent()}
        </Content>
      </AntLayout>
      <SettingsModal
        visible={settingsVisible}
        onClose={() => setSettingsVisible(false)}
      />
    </AntLayout>
  );
};

export default Layout;
