import React, { useState, useEffect } from 'react';
import { Table, Select, Button, Space, Typography, Alert } from 'antd';
import { PlusOutlined, DeleteOutlined } from '@ant-design/icons';
import { useExportStore, FieldMapping as FieldMappingType } from '../../stores';

const { Text } = Typography;
const { Option } = Select;

interface FieldMappingProps {
  sourceSql: string;
  sourceDataSourceId: string;
  targetDataSourceId: string;
}

// Mock source fields - in real implementation, this would be parsed from SQL or fetched from preview
const mockSourceFields = [
  { name: 'id', type: 'INT' },
  { name: 'name', type: 'VARCHAR' },
  { name: 'email', type: 'VARCHAR' },
  { name: 'created_at', type: 'DATETIME' },
];

// Mock target fields - in real implementation, this would be fetched from target table schema
const mockTargetFields = [
  { name: 'id', type: 'INT' },
  { name: 'name', type: 'VARCHAR' },
  { name: 'email', type: 'VARCHAR' },
  { name: 'created_time', type: 'DATETIME' },
];

const FieldMapping: React.FC<FieldMappingProps> = ({
  sourceSql,
  sourceDataSourceId,
  targetDataSourceId,
}) => {
  const { dbConfig, setFieldMappings } = useExportStore();
  const [mappings, setMappings] = useState<FieldMappingType[]>([]);
  const [sourceFields, setSourceFields] = useState<string[]>([]);
  const [targetFields, setTargetFields] = useState<string[]>([]);

  // Extract source fields from SQL (simplified - just show mock for now)
  useEffect(() => {
    // In real implementation, parse SQL or execute preview query
    setSourceFields(mockSourceFields.map((f) => f.name));
  }, [sourceSql, sourceDataSourceId]);

  // Get target fields
  useEffect(() => {
    if (targetDataSourceId) {
      // In real implementation, fetch from target database
      setTargetFields(mockTargetFields.map((f) => f.name));
    }
  }, [targetDataSourceId]);

  // Auto-mapping for fields with same name
  useEffect(() => {
    if (sourceFields.length > 0 && targetFields.length > 0 && mappings.length === 0) {
      const autoMappings: FieldMappingType[] = [];
      sourceFields.forEach((sourceField) => {
        if (targetFields.includes(sourceField)) {
          autoMappings.push({
            sourceField,
            targetField: sourceField,
          });
        }
      });
      if (autoMappings.length > 0) {
        setMappings(autoMappings);
        setFieldMappings(autoMappings);
      }
    }
  }, [sourceFields, targetFields]);

  const handleAddMapping = () => {
    const newMapping: FieldMappingType = {
      sourceField: sourceFields[0] || '',
      targetField: targetFields[0] || '',
    };
    const newMappings = [...mappings, newMapping];
    setMappings(newMappings);
    setFieldMappings(newMappings);
  };

  const handleRemoveMapping = (index: number) => {
    const newMappings = mappings.filter((_, i) => i !== index);
    setMappings(newMappings);
    setFieldMappings(newMappings);
  };

  const handleSourceFieldChange = (index: number, value: string) => {
    const newMappings = mappings.map((m, i) =>
      i === index ? { ...m, sourceField: value } : m
    );
    setMappings(newMappings);
    setFieldMappings(newMappings);
  };

  const handleTargetFieldChange = (index: number, value: string) => {
    const newMappings = mappings.map((m, i) =>
      i === index ? { ...m, targetField: value } : m
    );
    setMappings(newMappings);
    setFieldMappings(newMappings);
  };

  const columns = [
    {
      title: '源字段',
      dataIndex: 'sourceField',
      key: 'sourceField',
      render: (_: string, record: FieldMappingType, index: number) => (
        <Select
          value={record.sourceField}
          onChange={(value) => handleSourceFieldChange(index, value)}
          style={{ width: '100%' }}
          placeholder="选择源字段"
        >
          {sourceFields.map((field) => (
            <Option key={field} value={field}>
              {field}
            </Option>
          ))}
        </Select>
      ),
    },
    {
      title: '目标字段',
      dataIndex: 'targetField',
      key: 'targetField',
      render: (_: string, record: FieldMappingType, index: number) => (
        <Select
          value={record.targetField}
          onChange={(value) => handleTargetFieldChange(index, value)}
          style={{ width: '100%' }}
          placeholder="选择目标字段"
        >
          {targetFields.map((field) => (
            <Option key={field} value={field}>
              {field}
            </Option>
          ))}
        </Select>
      ),
    },
    {
      title: '操作',
      key: 'action',
      width: 80,
      render: (_: unknown, __: FieldMappingType, index: number) => (
        <Button
          type="text"
          danger
          icon={<DeleteOutlined />}
          onClick={() => handleRemoveMapping(index)}
        />
      ),
    },
  ];

  if (sourceFields.length === 0) {
    return (
      <Alert
        message="无法获取源字段"
        description="请确保SQL语句正确并能正常执行"
        type="warning"
        showIcon
      />
    );
  }

  return (
    <div style={{ marginTop: 16 }}>
      <Space style={{ marginBottom: 16 }}>
        <Text strong>字段映射</Text>
        <Text type="secondary">（同名字段已自动映射）</Text>
      </Space>

      <Table
        dataSource={mappings}
        columns={columns}
        rowKey={(_, index) => index?.toString() || ''}
        pagination={false}
        size="small"
        locale={{ emptyText: '暂无字段映射，请添加' }}
      />

      <Button
        type="dashed"
        onClick={handleAddMapping}
        icon={<PlusOutlined />}
        style={{ marginTop: 16, width: '100%' }}
      >
        添加字段映射
      </Button>
    </div>
  );
};

export default FieldMapping;
