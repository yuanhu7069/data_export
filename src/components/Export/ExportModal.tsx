import React, { useState, useEffect } from 'react';
import { Modal, Tabs, Form, Input, Select, Button, Alert, Space } from 'antd';
import { useExportStore, useDataSourceStore, DataSourceType } from '../../stores';
import { DatabaseOutlined, FileOutlined } from '@ant-design/icons';
import FieldMapping from './FieldMapping';
import ExportProgress from './ExportProgress';
import ExportResult from './ExportResult';
import FileExportTab from './FileExportTab';
import { invoke } from '@tauri-apps/api/core';

const { TabPane } = Tabs;
const { Option } = Select;

interface ExportModalProps {
  visible: boolean;
  onClose: () => void;
  sourceSql: string;
  sourceDataSourceId: string;
}

const ExportModal: React.FC<ExportModalProps> = ({
  visible,
  onClose,
  sourceSql,
  sourceDataSourceId,
}) => {
  const [form] = Form.useForm();
  const [fileForm] = Form.useForm();
  const {
    exportType,
    dbConfig,
    fileConfig,
    currentStep,
    setExportType,
    setTargetDataSource,
    setTargetTableName,
    setStep,
    resetExport,
    updateProgress,
  } = useExportStore();

  const { dataSources } = useDataSourceStore();
  const [activeTab, setActiveTab] = useState<'database' | 'file'>('database');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Filter database data sources
  const databaseDataSources = dataSources.filter(
    (ds) =>
      ds.source_type === DataSourceType.MySQL ||
      ds.source_type === DataSourceType.TiDB ||
      ds.source_type === DataSourceType.Oracle ||
      ds.source_type === DataSourceType.Hive
  );

  // Reset form when modal opens
  useEffect(() => {
    if (visible) {
      resetExport();
      setActiveTab('database');
      setError(null);
      form.resetFields();
      
      // Set default target data source if available
      if (databaseDataSources.length > 0 && !dbConfig.targetDataSourceId) {
        const defaultSource = databaseDataSources.find((ds) => ds.is_default);
        const targetSource = defaultSource || databaseDataSources[0];
        setTargetDataSource(targetSource.id);
        form.setFieldsValue({ targetDataSourceId: targetSource.id });
      }
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [visible]);

  const handleTabChange = (key: string) => {
    setActiveTab(key as 'database' | 'file');
    setExportType(key as 'database' | 'file');
  };

  const handleTargetDataSourceChange = (value: string) => {
    setTargetDataSource(value);
  };

  const handleTargetTableChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setTargetTableName(e.target.value);
  };

  const handleStartExport = async () => {
    console.log('[ExportModal] Starting export...', { exportType, sourceDataSourceId, sourceSql: sourceSql?.substring(0, 50) });
    try {
      if (exportType === 'database') {
        await form.validateFields();
      } else {
        await fileForm.validateFields();
      }

      setLoading(true);
      setError(null);
      setStep('progress');
      
      // Reset progress message
      updateProgress({ current: 0, total: 0, message: '正在初始化...', status: 'running' });

      if (exportType === 'database') {
        const values = form.getFieldsValue();
        console.log('[ExportModal] Calling execute_export_to_database with:', {
          sourceDataSourceId,
          targetDataSourceId: values.targetDataSourceId,
        });
        // Start database export
        await invoke('execute_export_to_database', {
          sql: sourceSql,
          sourceDataSourceId,
          config: {
            target_data_source_id: values.targetDataSourceId,
            target_table_name: values.targetTableName,
            field_mappings: dbConfig.fieldMappings,
          },
        });
      } else {
        console.log('[ExportModal] Calling execute_export_to_file');
        // Start file export
        await invoke('execute_export_to_file', {
          sql: sourceSql,
          sourceDataSourceId,
          config: {
            file_path: fileConfig.filePath,
            file_format: fileConfig.fileFormat,
            conflict_action: fileConfig.conflictAction,
            sheet_name: fileConfig.sheetName,
            include_header: fileConfig.includeHeader,
            apply_styling: fileConfig.applyStyling,
            delimiter: fileConfig.delimiter,
            encoding: fileConfig.encoding,
          },
        });
      }

      console.log('[ExportModal] Export command completed');
      setLoading(false);
    } catch (err: any) {
      setLoading(false);
      console.error('[ExportModal] Export error:', err);
      const errorMessage = err?.message || err?.toString() || '导出失败';
      setError(errorMessage);
      // Stay on config step to show error
      setStep('config');
    }
  };

  const renderConfigStep = () => (
    <Tabs activeKey={activeTab} onChange={handleTabChange}>
      <TabPane
        tab={
          <span>
            <DatabaseOutlined />
            数据库导出
          </span>
        }
        key="database"
      >
        <Form
          form={form}
          layout="vertical"
          style={{ marginTop: 16 }}
          initialValues={{
            targetDataSourceId: dbConfig.targetDataSourceId,
            targetTableName: dbConfig.targetTableName,
          }}
        >
          {databaseDataSources.length === 0 && (
            <Alert
              message="暂无数据库数据源"
              description="请先配置数据库数据源后再进行导出"
              type="warning"
              showIcon
              style={{ marginBottom: 16 }}
            />
          )}

          <Form.Item
            name="targetDataSourceId"
            label="目标数据源"
            rules={[{ required: true, message: '请选择目标数据源' }]}
          >
            <Select
              placeholder="请选择目标数据源"
              onChange={handleTargetDataSourceChange}
              disabled={databaseDataSources.length === 0}
            >
              {databaseDataSources.map((ds) => (
                <Option key={ds.id} value={ds.id}>
                  {ds.name} ({ds.source_type})
                </Option>
              ))}
            </Select>
          </Form.Item>

          <Form.Item
            name="targetTableName"
            label="目标表名"
            rules={[{ required: true, message: '请输入目标表名' }]}
          >
            <Input
              placeholder="请输入目标表名"
              onChange={handleTargetTableChange}
            />
          </Form.Item>

          <Alert
            message="覆盖模式"
            description="导出时将清空目标表原有数据，然后写入新数据。请确保目标表数据已备份。"
            type="info"
            showIcon
            style={{ marginBottom: 16 }}
          />

          <FieldMapping
            sourceSql={sourceSql}
            sourceDataSourceId={sourceDataSourceId}
            targetDataSourceId={dbConfig.targetDataSourceId}
          />
        </Form>
      </TabPane>

      <TabPane
        tab={
          <span>
            <FileOutlined />
            文件导出
          </span>
        }
        key="file"
      >
        <FileExportTab form={fileForm} />
      </TabPane>
    </Tabs>
  );

  const renderFooter = () => {
    if (currentStep === 'config') {
      const isDisabled =
        activeTab === 'database'
          ? databaseDataSources.length === 0
          : !fileConfig.filePath;

      return (
        <Space>
          <Button onClick={onClose}>取消</Button>
          <Button
            type="primary"
            onClick={handleStartExport}
            loading={loading}
            disabled={isDisabled}
          >
            开始导出
          </Button>
        </Space>
      );
    }
    return null;
  };

  return (
    <Modal
      title="数据导出"
      open={visible}
      onCancel={onClose}
      footer={renderFooter()}
      width={700}
      destroyOnClose
    >
      {error && (
        <Alert
          message="错误"
          description={error}
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          closable
          onClose={() => setError(null)}
        />
      )}

      {currentStep === 'config' && renderConfigStep()}
      {currentStep === 'progress' && <ExportProgress onClose={onClose} />}
      {currentStep === 'result' && <ExportResult onClose={onClose} sourceSql={sourceSql} sourceDataSourceId={sourceDataSourceId} />}
    </Modal>
  );
};

export default ExportModal;
