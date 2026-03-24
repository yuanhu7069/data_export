import React, { useEffect, useRef } from 'react';
import { Result, Button, Descriptions, Space, Typography, Tooltip } from 'antd';
import { CheckCircleOutlined, CloseCircleOutlined, ReloadOutlined, FolderOpenOutlined } from '@ant-design/icons';
import { useExportStore, useDataSourceStore } from '../../stores';
import { open as openShell } from '@tauri-apps/plugin-shell';

const { Text } = Typography;

interface ExportResultProps {
  onClose: () => void;
  sourceSql: string;
  sourceDataSourceId: string;
}

const ExportResultComponent: React.FC<ExportResultProps> = ({ onClose, sourceSql, sourceDataSourceId }) => {
  const { result, resetExport, setStep, exportType, addExportHistory, dbConfig } = useExportStore();
  const { dataSources } = useDataSourceStore();
  const historySavedRef = useRef(false);
  const prevResultRef = useRef<typeof result>(null);
  
  // Reset ref when component mounts
  useEffect(() => {
    historySavedRef.current = false;
    prevResultRef.current = null;
    console.log('[ExportResult] Component mounted, reset refs');
    
    return () => {
      console.log('[ExportResult] Component unmounting');
    };
  }, []);

  // Save to history when result becomes available (only once per result)
  useEffect(() => {
    // Only save if result is new (different from previous)
    const isNewResult = result && result !== prevResultRef.current;
    console.log('[ExportResult] useEffect check - result exists:', !!result, 'isNew:', isNewResult, 'alreadySaved:', historySavedRef.current);
    
    if (result && isNewResult && !historySavedRef.current) {
      historySavedRef.current = true;
      prevResultRef.current = result;
      
      const sourceDataSource = dataSources.find(ds => ds.id === sourceDataSourceId);
      const sourceName = sourceDataSource?.name || '未知数据源';
      
      // For database export, get target info from dbConfig if result doesn't have it
      let targetInfo: string;
      if (result.filePath) {
        targetInfo = result.filePath;
      } else {
        const targetDsName = result.targetDataSourceName 
          || dataSources.find(ds => ds.id === dbConfig.targetDataSourceId)?.name 
          || '未知数据源';
        const targetTable = result.targetTableName 
          || dbConfig.targetTableName 
          || '未知表';
        targetInfo = `${targetDsName}.${targetTable}`;
      }

      console.log('[ExportResult] Adding history:', {
        exportType: result.filePath ? 'file' : 'database',
        sourceDataSource: sourceName,
        targetInfo,
        resultTargetDs: result.targetDataSourceName,
        resultTargetTable: result.targetTableName,
        dbConfigTargetDs: dbConfig.targetDataSourceId,
        dbConfigTargetTable: dbConfig.targetTableName,
      });

      addExportHistory({
        exportType: result.filePath ? 'file' : 'database',
        sourceDataSource: sourceName,
        targetInfo,
        status: result.success ? 'success' : 'failed',
        rowCount: result.rowCount,
        durationMs: result.durationMs,
        errorMessage: result.error,
      });
    }
  }, [result, sourceDataSourceId, dataSources, addExportHistory, dbConfig]);

  if (!result) {
    return null;
  }

  const handleRetry = () => {
    resetExport();
    setStep('config');
  };

  const handleClose = () => {
    resetExport();
    onClose();
  };

  const handleOpenFolder = async () => {
    if (result.filePath) {
      try {
        // Open the parent directory of the file
        const path = result.filePath.replace(/\\/g, '/');
        const lastSlashIndex = path.lastIndexOf('/');
        const folderPath = lastSlashIndex > 0 ? path.substring(0, lastSlashIndex) : path;
        await openShell(folderPath);
      } catch (error) {
        console.error('Failed to open folder:', error);
      }
    }
  };

  const formatDuration = (ms: number): string => {
    if (ms < 1000) {
      return `${ms}毫秒`;
    }
    const seconds = Math.round(ms / 1000);
    if (seconds < 60) {
      return `${seconds}秒`;
    }
    const minutes = Math.floor(seconds / 60);
    const remainingSeconds = seconds % 60;
    return `${minutes}分${remainingSeconds}秒`;
  };

  // Determine if this is a file export
  const isFileExport = exportType === 'file' || result.filePath;

  if (result.success) {
    return (
      <Result
        status="success"
        icon={<CheckCircleOutlined />}
        title="导出成功"
        subTitle={isFileExport ? '数据已成功导出到文件' : '数据已成功导出到目标数据库'}
        extra={[
          <Button type="primary" key="close" onClick={handleClose}>
            完成
          </Button>,
        ]}
      >
        <Descriptions bordered column={1} size="small">
          {isFileExport ? (
            <>
              <Descriptions.Item label="文件路径">
                <Text copyable={{ text: result.filePath }}>
                  {result.filePath || '未知'}
                </Text>
              </Descriptions.Item>
              <Descriptions.Item label="导出行数">
                {result.rowCount.toLocaleString()} 条
              </Descriptions.Item>
              <Descriptions.Item label="耗时">
                {formatDuration(result.durationMs)}
              </Descriptions.Item>
              <Descriptions.Item label="操作">
                <Tooltip title="打开文件所在目录">
                  <Button
                    icon={<FolderOpenOutlined />}
                    onClick={handleOpenFolder}
                    size="small"
                  >
                    打开目录
                  </Button>
                </Tooltip>
              </Descriptions.Item>
            </>
          ) : (
            <>
              <Descriptions.Item label="目标数据源">
                {result.targetDataSourceName || '未知'}
              </Descriptions.Item>
              <Descriptions.Item label="目标表名">
                {result.targetTableName || '未知'}
              </Descriptions.Item>
              <Descriptions.Item label="导出行数">
                {result.rowCount.toLocaleString()} 条
              </Descriptions.Item>
              <Descriptions.Item label="耗时">
                {formatDuration(result.durationMs)}
              </Descriptions.Item>
            </>
          )}
        </Descriptions>
      </Result>
    );
  }

  return (
    <Result
      status="error"
      icon={<CloseCircleOutlined />}
      title="导出失败"
      subTitle={result.error || '导出过程中发生错误'}
      extra={[
        <Button key="retry" icon={<ReloadOutlined />} onClick={handleRetry}>
          重试
        </Button>,
        <Button key="close" onClick={handleClose}>
          关闭
        </Button>,
      ]}
    />
  );
};

export default ExportResultComponent;
