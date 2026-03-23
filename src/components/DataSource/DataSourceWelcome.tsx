import React from 'react';
import { Card, Typography, Space } from 'antd';
import { DatabaseOutlined } from '@ant-design/icons';

const { Title, Paragraph } = Typography;

const DataSourceWelcome: React.FC = () => {
  return (
    <Card>
      <Space direction="vertical" size="large" style={{ width: '100%' }}>
        <div style={{ textAlign: 'center', padding: '40px 0' }}>
          <DatabaseOutlined style={{ fontSize: 64, color: '#1890ff' }} />
          <Title level={3} style={{ marginTop: 16 }}>
            数据源管理
          </Title>
          <Paragraph type="secondary">
            创建和管理您的数据源连接，支持 MySQL、TiDB、Oracle、Hive
            等多种数据库
          </Paragraph>
        </div>

        <div style={{ padding: '0 20px' }}>
          <Title level={4}>支持的数据源类型</Title>
          <ul style={{ lineHeight: '1.8' }}>
            <li>
              <strong>MySQL</strong> - 最流行的开源关系数据库
            </li>
            <li>
              <strong>TiDB</strong> - 分布式 NewSQL 数据库
            </li>
            <li>
              <strong>Oracle</strong> - 企业级关系数据库
            </li>
            <li>
              <strong>Hive</strong> - 大数据仓库
            </li>
          </ul>

          <Title level={4} style={{ marginTop: 24 }}>
            功能特点
          </Title>
          <ul style={{ lineHeight: '1.8' }}>
            <li>支持数据源的创建、编辑和删除</li>
            <li>提供连接测试功能，确保配置正确</li>
            <li>支持设置默认数据源</li>
            <li>密码加密存储，保障安全</li>
          </ul>
        </div>
      </Space>
    </Card>
  );
};

export default DataSourceWelcome;
