import React, { useState, useEffect } from 'react';
import {
  Table,
  Button,
  Modal,
  Form,
  Input,
  InputNumber,
  Select,
  message,
  Space,
  Popconfirm,
  Tag,
  Divider,
  Card,
} from 'antd';
import {
  PlusOutlined,
  EditOutlined,
  DeleteOutlined,
  CheckCircleOutlined,
  CloseCircleOutlined,
  ThunderboltOutlined,
} from '@ant-design/icons';
import {
  useDataSourceStore,
  DataSourceType,
} from '../../stores/dataSourceStore';
import type {
  DataSource,
  MySQLConfig,
  TiDBConfig,
  OracleConfig,
  HiveConfig,
} from '../../stores/dataSourceStore';

const { Option } = Select;

const DataSourceList: React.FC = () => {
  const {
    dataSources,
    isLoading,
    fetchDataSources,
    deleteDataSource,
    testConnection,
    setDefaultDataSource,
    clearError,
  } = useDataSourceStore();
  const [modalVisible, setModalVisible] = useState(false);
  const [editingDataSource, setEditingDataSource] = useState<DataSource | null>(
    null
  );
  const [form] = Form.useForm();
  const [testResultVisible, setTestResultVisible] = useState(false);
  const [testResult, setTestResult] = useState<{
    success: boolean;
    message: string;
  }>({ success: false, message: '' });

  useEffect(() => {
    fetchDataSources();
  }, [fetchDataSources]);

  const handleCreate = () => {
    setEditingDataSource(null);
    form.resetFields();
    setModalVisible(true);
  };

  const handleEdit = (dataSource: DataSource) => {
    setEditingDataSource(dataSource);
    const config = dataSource.config as
      | MySQLConfig
      | TiDBConfig
      | OracleConfig
      | HiveConfig;

    // Get database/service name based on config type
    const databaseOrServiceName = (config as OracleConfig).service_name
      ? { service_name: (config as OracleConfig).service_name }
      : {
          database: (config as MySQLConfig | TiDBConfig | HiveConfig).database,
        };

    form.setFieldsValue({
      name: dataSource.name,
      sourceType: dataSource.source_type,
      host: config.host,
      port: config.port,
      ...databaseOrServiceName,
      username: config.username,
      password: '', // Don't show existing password
    });
    setModalVisible(true);
  };

  const handleDelete = async (id: string) => {
    try {
      await deleteDataSource(id);
      message.success('数据源删除成功');
      await fetchDataSources();
    } catch (error) {
      message.error('删除失败');
    }
  };

  const handleTestConnection = async (id: string) => {
    try {
      const result = await testConnection(id);
      setTestResult({ success: true, message: result });
      setTestResultVisible(true);
    } catch (error) {
      const errorMessage =
        error instanceof Error ? error.message : '连接测试失败';
      setTestResult({ success: false, message: errorMessage });
      setTestResultVisible(true);
    }
  };

  const handleSetDefault = async (id: string) => {
    try {
      await setDefaultDataSource(id);
      message.success('默认数据源设置成功');
      await fetchDataSources();
    } catch (error) {
      message.error('设置失败');
    }
  };

  const handleSubmit = async () => {
    try {
      const values = await form.validateFields();
      const {
        name,
        sourceType,
        host,
        port,
        database,
        service_name,
        username,
        password,
      } = values;

      let config: any;

      if (sourceType === DataSourceType.Oracle) {
        config = {
          Database: {
            type: 'oracle',
            host,
            port,
            service_name,
            username,
            password,
          },
        };
      } else if (sourceType === DataSourceType.Hive) {
        config = {
          Database: {
            type: 'hive',
            host,
            port,
            database,
            username,
            password,
          },
        };
      } else {
        // MySQL or TiDB
        config = {
          Database: {
            type: sourceType as 'mysql' | 'tidb',
            host,
            port,
            database,
            username,
            password,
          },
        };
      }

      if (editingDataSource) {
        await useDataSourceStore
          .getState()
          .updateDataSource(editingDataSource.id, name, config);
        message.success('数据源更新成功');
      } else {
        await useDataSourceStore
          .getState()
          .createDataSource(name, sourceType, config);
        message.success('数据源创建成功');
      }

      setModalVisible(false);
      form.resetFields();
      await fetchDataSources();
    } catch (error) {
      if (
        error instanceof Error &&
        error.message !== 'Form validation failed'
      ) {
        message.error(editingDataSource ? '更新失败' : '创建失败');
      }
    }
  };

  const columns = [
    {
      title: '数据源名称',
      dataIndex: 'name',
      key: 'name',
      render: (text: string, record: DataSource) => (
        <Space>
          {text}
          {record.is_default && <Tag color="blue">默认</Tag>}
        </Space>
      ),
    },
    {
      title: '类型',
      dataIndex: 'source_type',
      key: 'source_type',
      render: (type: DataSourceType) => {
        const typeMap: Record<DataSourceType, { color: string; text: string }> =
          {
            [DataSourceType.MySQL]: { color: 'green', text: 'MySQL' },
            [DataSourceType.TiDB]: { color: 'blue', text: 'TiDB' },
            [DataSourceType.Oracle]: { color: 'orange', text: 'Oracle' },
            [DataSourceType.Hive]: { color: 'purple', text: 'Hive' },
            [DataSourceType.Excel]: { color: 'cyan', text: 'Excel' },
            [DataSourceType.Csv]: { color: 'geekblue', text: 'CSV' },
          };
        const { color, text } = typeMap[type] || {
          color: 'default',
          text: type,
        };
        return <Tag color={color}>{text}</Tag>;
      },
    },
    {
      title: '主机',
      key: 'host',
      render: (_: any, record: DataSource) => {
        const config = record.config.Database || record.config.File;
        return (config as any)?.host || '-';
      },
    },
    {
      title: '端口',
      key: 'port',
      render: (_: any, record: DataSource) => {
        const config = record.config.Database || record.config.File;
        return (config as any)?.port || '-';
      },
    },
    {
      title: '数据库',
      key: 'database',
      render: (_: any, record: DataSource) => {
        const config = record.config.Database || record.config.File;
        return (config as any)?.database || '-';
      },
    },
    {
      title: '操作',
      key: 'actions',
      render: (_: any, record: DataSource) => (
        <Space>
          <Button
            type="link"
            size="small"
            icon={<ThunderboltOutlined />}
            onClick={() => handleTestConnection(record.id)}
          >
            测试连接
          </Button>
          {!record.is_default && (
            <Button
              type="link"
              size="small"
              onClick={() => handleSetDefault(record.id)}
            >
              设为默认
            </Button>
          )}
          <Button
            type="link"
            size="small"
            icon={<EditOutlined />}
            onClick={() => handleEdit(record)}
          >
            编辑
          </Button>
          <Popconfirm
            title="确认删除"
            description="确定要删除这个数据源吗?"
            onConfirm={() => handleDelete(record.id)}
            okText="确定"
            cancelText="取消"
          >
            <Button type="link" size="small" danger icon={<DeleteOutlined />}>
              删除
            </Button>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  return (
    <Card
      title="数据源管理"
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={handleCreate}>
          新建数据源
        </Button>
      }
    >
      <Table
        columns={columns}
        dataSource={dataSources}
        rowKey="id"
        loading={isLoading}
        pagination={{
          pageSize: 10,
          showSizeChanger: true,
          showTotal: (total) => `共 ${total} 条`,
        }}
      />

      <Modal
        title={editingDataSource ? '编辑数据源' : '新建数据源'}
        open={modalVisible}
        onOk={handleSubmit}
        onCancel={() => {
          setModalVisible(false);
          form.resetFields();
          clearError();
        }}
        width={600}
        destroyOnClose
      >
        <Form form={form} layout="vertical">
          <Form.Item
            label="数据源名称"
            name="name"
            rules={[{ required: true, message: '请输入数据源名称' }]}
          >
            <Input placeholder="请输入数据源名称" />
          </Form.Item>

          <Form.Item
            label="数据源类型"
            name="sourceType"
            rules={[{ required: true, message: '请选择数据源类型' }]}
          >
            <Select
              placeholder="请选择数据源类型"
              disabled={!!editingDataSource}
            >
              <Option value={DataSourceType.MySQL}>MySQL</Option>
              <Option value={DataSourceType.TiDB}>TiDB</Option>
              <Option value={DataSourceType.Oracle}>Oracle</Option>
              <Option value={DataSourceType.Hive}>Hive</Option>
            </Select>
          </Form.Item>

          <Divider>数据库连接配置</Divider>

          <Form.Item
            noStyle
            shouldUpdate={(prevValues, currentValues) =>
              prevValues.sourceType !== currentValues.sourceType
            }
          >
            {({ getFieldValue }) =>
              getFieldValue('sourceType') === DataSourceType.Oracle ? (
                <Form.Item
                  label="服务名"
                  name="service_name"
                  rules={[{ required: true, message: '请输入服务名' }]}
                >
                  <Input placeholder="请输入 Oracle 服务名" />
                </Form.Item>
              ) : (
                <Form.Item
                  label="数据库名"
                  name="database"
                  rules={[{ required: true, message: '请输入数据库名' }]}
                >
                  <Input placeholder="请输入数据库名称" />
                </Form.Item>
              )
            }
          </Form.Item>

          <Form.Item
            label="主机地址"
            name="host"
            rules={[{ required: true, message: '请输入主机地址' }]}
          >
            <Input placeholder="例如: localhost 或 127.0.0.1" />
          </Form.Item>

          <Form.Item
            label="端口"
            name="port"
            rules={[{ required: true, message: '请输入端口号' }]}
          >
            <InputNumber
              style={{ width: '100%' }}
              placeholder="例如: 3306"
              min={1}
              max={65535}
            />
          </Form.Item>

          <Form.Item
            label="用户名"
            name="username"
            rules={[{ required: true, message: '请输入用户名' }]}
          >
            <Input placeholder="请输入数据库用户名" />
          </Form.Item>

          <Form.Item
            label="密码"
            name="password"
            rules={
              editingDataSource
                ? []
                : [{ required: true, message: '请输入密码' }]
            }
          >
            <Input.Password
              placeholder={
                editingDataSource ? '留空则不修改密码' : '请输入数据库密码'
              }
            />
          </Form.Item>
        </Form>
      </Modal>

      <Modal
        title="连接测试结果"
        open={testResultVisible}
        onOk={() => setTestResultVisible(false)}
        onCancel={() => setTestResultVisible(false)}
        footer={[
          <Button key="close" onClick={() => setTestResultVisible(false)}>
            关闭
          </Button>,
        ]}
      >
        <div style={{ textAlign: 'center', padding: '20px 0' }}>
          {testResult.success ? (
            <>
              <CheckCircleOutlined style={{ fontSize: 48, color: '#52c41a' }} />
              <p style={{ fontSize: 16, marginTop: 16 }}>
                {testResult.message}
              </p>
            </>
          ) : (
            <>
              <CloseCircleOutlined style={{ fontSize: 48, color: '#ff4d4f' }} />
              <p style={{ fontSize: 16, marginTop: 16 }}>
                {testResult.message}
              </p>
            </>
          )}
        </div>
      </Modal>
    </Card>
  );
};

export default DataSourceList;
