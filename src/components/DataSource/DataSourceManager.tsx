import React from 'react';
import { Tabs } from 'antd';
import { DatabaseOutlined, PlusOutlined } from '@ant-design/icons';
import DataSourceList from './DataSourceList';
import DataSourceWelcome from './DataSourceWelcome';

const { TabPane } = Tabs;

const DataSourceManager: React.FC = () => {
  return (
    <Tabs defaultActiveKey="welcome" size="large">
      <TabPane
        tab={
          <span>
            <DatabaseOutlined />
            数据源管理
          </span>
        }
        key="welcome"
      >
        <DataSourceWelcome />
      </TabPane>
      <TabPane
        tab={
          <span>
            <PlusOutlined />
            数据源列表
          </span>
        }
        key="list"
      >
        <DataSourceList />
      </TabPane>
    </Tabs>
  );
};

export default DataSourceManager;
