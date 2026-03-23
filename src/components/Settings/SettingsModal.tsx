import React from 'react';
import { Modal, Tabs, Button, message } from 'antd';
import { GeneralSettings } from './GeneralSettings';
import { ThemeSettings } from './ThemeSettings';
import { useConfigStore } from '../../stores/configStore';

const { TabPane } = Tabs;

interface SettingsModalProps {
  visible: boolean;
  onClose: () => void;
}

export const SettingsModal: React.FC<SettingsModalProps> = ({
  visible,
  onClose,
}) => {
  const {
    appSettings,
    loadSettings,
    saveSettings,
    exportConfig,
    importConfig,
    isLoading,
    error,
    clearError,
  } = useConfigStore();

  React.useEffect(() => {
    if (visible) {
      loadSettings();
    }
  }, [visible, loadSettings]);

  React.useEffect(() => {
    if (error) {
      message.error(error);
      clearError();
    }
  }, [error, clearError]);

  const handleExport = async () => {
    try {
      const config = await exportConfig();
      const blob = new Blob([config], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = 'config.json';
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
      URL.revokeObjectURL(url);
      message.success('配置导出成功');
    } catch (err) {
      message.error('配置导出失败');
    }
  };

  const handleImport = () => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.json';
    input.onchange = async (e) => {
      const file = (e.target as HTMLInputElement).files?.[0];
      if (file) {
        const reader = new FileReader();
        reader.onload = async (event) => {
          try {
            const content = event.target?.result as string;
            await importConfig(content);
            message.success('配置导入成功');
          } catch (err) {
            message.error('配置导入失败');
          }
        };
        reader.readAsText(file);
      }
    };
    input.click();
  };

  return (
    <Modal
      title="设置"
      open={visible}
      onCancel={onClose}
      footer={[
        <Button key="export" onClick={handleExport} loading={isLoading}>
          导出配置
        </Button>,
        <Button key="import" onClick={handleImport} loading={isLoading}>
          导入配置
        </Button>,
        <Button key="close" onClick={onClose}>
          关闭
        </Button>,
      ]}
      width={800}
    >
      <Tabs defaultActiveKey="general">
        <TabPane tab="常规设置" key="general">
          {appSettings && (
            <GeneralSettings settings={appSettings} onSave={saveSettings} />
          )}
        </TabPane>
        <TabPane tab="主题设置" key="theme">
          {appSettings && (
            <ThemeSettings settings={appSettings} onSave={saveSettings} />
          )}
        </TabPane>
      </Tabs>
    </Modal>
  );
};
