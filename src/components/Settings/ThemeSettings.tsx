import React from 'react';
import { Form, Radio, Button, message, Space } from 'antd';
import type { AppSettings } from '../../stores/configStore';

interface ThemeSettingsProps {
  settings: AppSettings;
  onSave: (settings: AppSettings) => Promise<void>;
}

export const ThemeSettings: React.FC<ThemeSettingsProps> = ({
  settings,
  onSave,
}) => {
  const [form] = Form.useForm();
  const [loading, setLoading] = React.useState(false);

  const handleSave = async () => {
    try {
      const values = await form.validateFields();
      setLoading(true);
      await onSave({
        ...settings,
        ...values,
      });
      message.success('主题设置已保存');

      // Apply theme change
      document.documentElement.setAttribute('data-theme', values.theme);
    } catch (error) {
      if (error instanceof Error) {
        message.error(error.message);
      }
    } finally {
      setLoading(false);
    }
  };

  const handleThemeChange = (value: string) => {
    // Preview theme change
    document.documentElement.setAttribute('data-theme', value);
  };

  return (
    <Form
      form={form}
      layout="vertical"
      initialValues={settings}
      style={{ marginTop: 24 }}
    >
      <Form.Item
        label="主题"
        name="theme"
        rules={[{ required: true, message: '请选择主题' }]}
      >
        <Radio.Group onChange={(e) => handleThemeChange(e.target.value)}>
          <Radio.Button value="light">亮色主题</Radio.Button>
          <Radio.Button value="dark">暗色主题</Radio.Button>
        </Radio.Group>
      </Form.Item>

      <Form.Item>
        <Space>
          <Button type="primary" onClick={handleSave} loading={loading}>
            保存设置
          </Button>
          <Button
            onClick={() => {
              form.resetFields();
              document.documentElement.setAttribute(
                'data-theme',
                settings.theme
              );
            }}
          >
            重置
          </Button>
        </Space>
      </Form.Item>
    </Form>
  );
};
