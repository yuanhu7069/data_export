import React, { useEffect, useState } from 'react';
import { Progress, Typography, Button, Space, Result, Spin, Tooltip } from 'antd';
import { listen } from '@tauri-apps/api/event';
import { useExportStore } from '../../stores';
import { LoadingOutlined, CheckCircleOutlined, CloseCircleOutlined } from '@ant-design/icons';

const { Text, Title, Paragraph } = Typography;

interface ExportProgressProps {
  onClose: () => void;
}

interface ProgressEvent {
  current: number;
  total: number;
  message: string;
}

const ExportProgress: React.FC<ExportProgressProps> = ({ onClose }) => {
  const { progress, updateProgress, setStep, setResult, fileConfig, exportType, dbConfig } = useExportStore();
  const [unlisten, setUnlisten] = useState<(() => void) | null>(null);
  const [diagnosticMsg, setDiagnosticMsg] = useState<string>('');
  const [eventReceived, setEventReceived] = useState(false);

  useEffect(() => {
    console.log('[ExportProgress] Component mounted, setting up event listener...');
    
    // Listen for progress events from backend
    const setupListener = async () => {
      try {
        const unlistenFn = await listen<ProgressEvent>('export-progress', (event) => {
          console.log('[ExportProgress] Received event:', event.payload);
          setEventReceived(true);
          const { current, total, message } = event.payload;
          
          updateProgress({
            current,
            total,
            message,
          });

          // Check if export is complete
          if (current === total && total > 0) {
            // Export completed successfully
            // Build result based on export type
            const baseResult = {
              success: true,
              rowCount: current,
              durationMs: 0, // Will be set by backend
            };
            
            if (exportType === 'file') {
              // File export: include file path
              setResult({
                ...baseResult,
                filePath: fileConfig.filePath,
              });
            } else {
              // Database export: include target info
              setResult({
                ...baseResult,
                targetDataSourceName: dbConfig.targetDataSourceId,
                targetTableName: dbConfig.targetTableName,
              });
            }
            setStep('result');
          }
        });
        
        setUnlisten(() => unlistenFn);
        console.log('[ExportProgress] Event listener setup complete');
        
        // Set a diagnostic message if no event received within 3 seconds
        setTimeout(() => {
          if (!eventReceived) {
            setDiagnosticMsg('等待后端响应超过3秒...如果长时间无响应，可能是：\n1. 后端执行卡住\n2. 事件监听未建立\n3. SQL执行出错未返回');
          }
        }, 3000);
        
        // Set another message after 10 seconds
        setTimeout(() => {
          if (!eventReceived) {
            setDiagnosticMsg('等待后端响应超过10秒！\n请检查：\n1. 后端日志是否有错误\n2. 数据源连接是否正常\n3. SQL是否正确执行');
          }
        }, 10000);
      } catch (error) {
        console.error('[ExportProgress] Failed to setup event listener:', error);
        setDiagnosticMsg('事件监听设置失败: ' + String(error));
      }
    };

    setupListener();

    return () => {
      console.log('[ExportProgress] Component unmounting, cleaning up listener...');
      if (unlisten) {
        unlisten();
      }
    };
  }, [eventReceived]);

  const handleCancel = () => {
    // In real implementation, would send cancel signal to backend
    updateProgress({
      status: 'cancelled',
      message: '导出已取消',
    });
    setStep('result');
  };

  const percent = progress.total > 0 
    ? Math.round((progress.current / progress.total) * 100) 
    : 0;

  return (
    <div style={{ padding: '24px 0', textAlign: 'center' }}>
      <Spin
        indicator={<LoadingOutlined style={{ fontSize: 48 }} spin />}
        style={{ marginBottom: 24 }}
      />
      
      <Title level={4}>正在导出数据...</Title>
      
      <div style={{ margin: '24px 0' }}>
        <Progress
          percent={percent}
          status={progress.status === 'error' ? 'exception' : 'active'}
          strokeWidth={12}
          style={{ maxWidth: 500, margin: '0 auto' }}
        />
      </div>

      <Space direction="vertical" size="middle" style={{ marginBottom: 24, maxWidth: 500, margin: '0 auto 24px' }}>
        <Tooltip title={progress.message.length > 50 ? progress.message : undefined}>
          <Paragraph 
            strong 
            style={{ 
              margin: 0,
              maxWidth: 500,
              overflow: 'hidden',
              textOverflow: 'ellipsis',
              whiteSpace: 'nowrap',
            }}
          >
            {progress.message || '等待后端响应...'}
          </Paragraph>
        </Tooltip>
        {progress.total > 0 && (
          <Text type="secondary">
            已处理: {progress.current} / {progress.total} 条
          </Text>
        )}
        {diagnosticMsg && (
          <Text type="warning" style={{ fontSize: 12, whiteSpace: 'pre-line', textAlign: 'left' }}>
            {diagnosticMsg}
          </Text>
        )}
      </Space>

      <div>
        <Button danger onClick={handleCancel}>
          取消导出
        </Button>
      </div>
    </div>
  );
};

export default ExportProgress;
