import React from 'react';
import { List, Tag, Typography, Empty, Button, Popconfirm, Space, Tooltip } from 'antd';
import { DeleteOutlined, HistoryOutlined, FileExcelOutlined, DatabaseOutlined, CheckCircleOutlined, CloseCircleOutlined } from '@ant-design/icons';
import { useExportStore, ExportHistoryEntry } from '../../stores';
import dayjs from 'dayjs';

const { Text, Paragraph } = Typography;

interface ExportHistoryProps {
  onViewDetail?: (entry: ExportHistoryEntry) => void;
}

const ExportHistory: React.FC<ExportHistoryProps> = ({ onViewDetail }) => {
  const { exportHistory, clearExportHistory } = useExportStore();

  const formatDuration = (ms: number): string => {
    if (ms < 1000) {
      return `${ms}ms`;
    }
    const seconds = Math.round(ms / 1000);
    if (seconds < 60) {
      return `${seconds}s`;
    }
    const minutes = Math.floor(seconds / 60);
    const remainingSeconds = seconds % 60;
    return `${minutes}m${remainingSeconds}s`;
  };

  const formatTime = (timestamp: string): string => {
    return dayjs(timestamp).format('MM-DD HH:mm');
  };

  const getStatusTag = (status: string) => {
    if (status === 'success') {
      return <Tag icon={<CheckCircleOutlined />} color="success">成功</Tag>;
    }
    return <Tag icon={<CloseCircleOutlined />} color="error">失败</Tag>;
  };

  const getTypeIcon = (type: string) => {
    if (type === 'file') {
      return <FileExcelOutlined style={{ color: '#52c41a' }} />;
    }
    return <DatabaseOutlined style={{ color: '#1890ff' }} />;
  };

  const getTypeLabel = (type: string) => {
    return type === 'file' ? '文件导出' : '数据库导出';
  };

  if (exportHistory.length === 0) {
    return (
      <div style={{ padding: '24px 16px' }}>
        <Empty
          image={<HistoryOutlined style={{ fontSize: 48, color: '#d9d9d9' }} />}
          description={
            <Space direction="vertical" size="small">
              <Text type="secondary">暂无导出记录</Text>
              <Text type="secondary" style={{ fontSize: 12 }}>
                执行导出操作后，记录将显示在这里
              </Text>
            </Space>
          }
        />
      </div>
    );
  }

  return (
    <div style={{ padding: '16px' }}>
      <div style={{ marginBottom: 16, display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <Text strong style={{ fontSize: 16 }}>
          <HistoryOutlined style={{ marginRight: 8 }} />
          导出历史
        </Text>
        <Popconfirm
          title="清空历史记录"
          description="确定要清空所有导出历史记录吗？此操作不可恢复。"
          onConfirm={clearExportHistory}
          okText="确定"
          cancelText="取消"
        >
          <Button
            size="small"
            danger
            icon={<DeleteOutlined />}
          >
            清空
          </Button>
        </Popconfirm>
      </div>

      <List
        size="small"
        dataSource={exportHistory}
        renderItem={(item) => (
          <List.Item
            style={{ 
              padding: '12px 0',
              borderBottom: '1px solid #f0f0f0',
              cursor: onViewDetail ? 'pointer' : 'default',
            }}
            onClick={() => onViewDetail?.(item)}
          >
            <div style={{ width: '100%' }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 4 }}>
                <Space>
                  {getTypeIcon(item.exportType)}
                  <Text strong>{getTypeLabel(item.exportType)}</Text>
                  {getStatusTag(item.status)}
                </Space>
                <Text type="secondary" style={{ fontSize: 12 }}>
                  {formatTime(item.timestamp)}
                </Text>
              </div>
              
              <Tooltip title={item.targetInfo}>
                <Paragraph
                  ellipsis={{ rows: 1 }}
                  style={{ margin: 0, fontSize: 12, color: '#666' }}
                >
                  目标: {item.targetInfo}
                </Paragraph>
              </Tooltip>
              
              <div style={{ marginTop: 4, fontSize: 12, color: '#999' }}>
                <Space size="middle">
                  <span>行数: {item.rowCount.toLocaleString()}</span>
                  <span>耗时: {formatDuration(item.durationMs)}</span>
                </Space>
              </div>
              
              {item.errorMessage && (
                <div style={{ marginTop: 4 }}>
                  <Text type="danger" style={{ fontSize: 12 }}>
                    错误: {item.errorMessage}
                  </Text>
                </div>
              )}
            </div>
          </List.Item>
        )}
      />
    </div>
  );
};

export default ExportHistory;
