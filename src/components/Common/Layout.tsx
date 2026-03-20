import React from 'react';
import { Layout as AntLayout, Typography } from 'antd';

const { Header, Content } = AntLayout;
const { Title } = Typography;

const Layout: React.FC = () => {
  return (
    <AntLayout style={{ minHeight: '100vh' }}>
      <Header style={{ background: '#001529', padding: '0 20px' }}>
        <Title
          level={3}
          style={{ color: '#fff', margin: 0, lineHeight: '64px' }}
        >
          数据导出工具
        </Title>
      </Header>
      <Content style={{ padding: '20px' }}>
        <div
          style={{
            background: '#fff',
            minHeight: 360,
            padding: '24px',
            borderRadius: '4px',
          }}
        >
          <Title level={4}>基础框架搭建完成</Title>
          <p>Tauri + React + TypeScript + Vite + Ant Design</p>
        </div>
      </Content>
    </AntLayout>
  );
};

export default Layout;
