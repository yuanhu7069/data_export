import React, { useState, useEffect } from 'react';
import { Layout as AntLayout, Typography, Button, Menu, Card, Select, message, Drawer } from 'antd';
import { SettingOutlined, DatabaseOutlined, ExportOutlined, HistoryOutlined } from '@ant-design/icons';
import { SettingsModal } from '../Settings';
import { DataSourceManager } from '../DataSource';
import { SqlEditor } from '../SqlInput';
import { ExportModal, ExportHistory } from '../Export';
import { useConfigStore } from '../../stores/configStore';
import { useDataSourceStore, useSqlInputStore, useExportStore } from '../../stores';

const { Header, Content, Sider } = AntLayout;
const { Title } = Typography;
const { Option } = Select;

const Layout: React.FC = () => {
  const [settingsVisible, setSettingsVisible] = useState(false);
  const [exportModalVisible, setExportModalVisible] = useState(false);
  const [historyDrawerVisible, setHistoryDrawerVisible] = useState(false);
  const [selectedMenu, setSelectedMenu] = useState('datasource');
  const [selectedDataSource, setSelectedDataSource] = useState<string>('');
  const [siderCollapsed, setSiderCollapsed] = useState(false);
  const { appSettings, loadSettings } = useConfigStore();
  const { dataSources, fetchDataSources } = useDataSourceStore();
  const { currentSql } = useSqlInputStore();
  const { loadExportHistory, currentStep } = useExportStore();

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
    // Fetch data sources on mount
    fetchDataSources();
    // Load export history from localStorage
    loadExportHistory();
  }, [loadSettings, appSettings, fetchDataSources, loadExportHistory]);

  // Set default data source when data sources are loaded
  useEffect(() => {
    if (dataSources.length > 0 && !selectedDataSource) {
      const defaultSource = dataSources.find((ds) => ds.is_default);
      if (defaultSource) {
        setSelectedDataSource(defaultSource.id);
      } else {
        setSelectedDataSource(dataSources[0].id);
      }
    }
  }, [dataSources, selectedDataSource]);

  const handleExportClick = () => {
    // Validate SQL input
    if (!currentSql || currentSql.trim() === '') {
      message.error('请先输入SQL语句');
      return;
    }
    
    // Validate data source selection
    if (!selectedDataSource) {
      message.error('请先选择数据源');
      return;
    }
    
    setExportModalVisible(true);
  };

  const handleExportModalClose = () => {
    setExportModalVisible(false);
  };

  const renderMainContent = () => {
    if (selectedMenu === 'datasource') {
      return <DataSourceManager />;
    }
    return (
      <div style={{ display: 'flex', flexDirection: 'column', height: '100%', gap: '16px' }}>
        {/* SQL Input Area */}
        <Card
          title="SQL 输入"
          style={{ flex: 1, display: 'flex', flexDirection: 'column' }}
          bodyStyle={{ flex: 1, padding: '12px', display: 'flex', flexDirection: 'column' }}
        >
          <div style={{ flex: 1, minHeight: '200px' }}>
            <SqlEditor />
          </div>
        </Card>

        {/* Operation Area */}
        <Card title="操作区" bodyStyle={{ padding: '16px' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: '16px' }}>
            <span>数据源:</span>
            <Select
              style={{ width: 200 }}
              value={selectedDataSource}
              onChange={setSelectedDataSource}
              placeholder="请选择数据源"
            >
              {dataSources.map((ds) => (
                <Option key={ds.id} value={ds.id}>
                  {ds.name}
                </Option>
              ))}
            </Select>
            <Button 
              type="primary" 
              icon={<ExportOutlined />}
              onClick={handleExportClick}
              disabled={currentStep === 'progress'}
              loading={currentStep === 'progress'}
            >
              导出
            </Button>
          </div>
        </Card>
      </div>
    );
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
        <Title level={3} style={{ color: getTextColor(), margin: 0, lineHeight: '64px' }}>
          数据导出工具
        </Title>
        <div>
          <Button
            type="text"
            icon={<HistoryOutlined />}
            onClick={() => setHistoryDrawerVisible(true)}
            style={{ color: getTextColor(), marginRight: 8 }}
          >
            历史
          </Button>
          <Button
            type="text"
            icon={<SettingOutlined />}
            onClick={() => setSettingsVisible(true)}
            style={{ color: getTextColor() }}
          >
            设置
          </Button>
        </div>
      </Header>
      <AntLayout>
        <Sider
          collapsible
          collapsed={siderCollapsed}
          onCollapse={setSiderCollapsed}
          theme="light"
          width={200}
          style={{ borderRight: '1px solid #f0f0f0' }}
        >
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
              {
                key: 'export',
                icon: <ExportOutlined />,
                label: '数据导出',
              },
            ]}
          />
        </Sider>
        <Content style={{ padding: '20px', background: getContentBgColor() }}>
          {renderMainContent()}
        </Content>
      </AntLayout>
      <SettingsModal visible={settingsVisible} onClose={() => setSettingsVisible(false)} />
      <ExportModal
        visible={exportModalVisible}
        onClose={handleExportModalClose}
        sourceSql={currentSql}
        sourceDataSourceId={selectedDataSource}
      />
      <Drawer
        title="导出历史"
        placement="right"
        onClose={() => setHistoryDrawerVisible(false)}
        open={historyDrawerVisible}
        width={360}
      >
        <ExportHistory />
      </Drawer>
    </AntLayout>
  );
};

export default Layout;
