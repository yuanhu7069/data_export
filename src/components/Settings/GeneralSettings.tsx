import React from 'react';
import { Form, InputNumber, Switch, Button, message, Space } from 'antd';
import type { AppSettings } from '../../stores/configStore';

interface GeneralSettingsProps {
  settings: AppSettings;
  onSave: (settings: AppSettings) => Promise<void>;
}

export const GeneralSettings: React.FC<GeneralSettingsProps> = ({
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
      message.success('设置已保存');
    } catch (error) {
      if (error instanceof Error) {
        message.error(error.message);
      }
    } finally {
      setLoading(false);
    }
  };

  return (
    <Form
      form={form}
      layout="vertical"
      initialValues={settings}
      style={{ marginTop: 24 }}
    >
      <Form.Item label="自动保存" name="autoSave" valuePropName="checked">
        <Switch />
      </Form.Item>

      <Form.Item
        label="保存间隔（秒）"
        name="saveInterval"
        rules={[
          { required: true, message: '请输入保存间隔' },
          { type: 'number', min: 10, message: '最小间隔为10秒' },
        ]}
      >
        <InputNumber min={10} max={3600} style={{ width: '100%' }} />
      </Form.Item>

      <Form.Item label="语言" name="language">
        <InputNumber disabled style={{ width: '100%' }} />
      </Form.Item>

      <Form.Item>
        <Space>
          <Button type="primary" onClick={handleSave} loading={loading}>
            保存设置
          </Button>
          <Button onClick={() => form.resetFields()}>重置</Button>
        </Space>
      </Form.Item>
    </Form>
  );
};
