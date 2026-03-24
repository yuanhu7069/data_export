import React from 'react';
import { Form, Input, Select, Button, Radio, Alert, Tooltip, Switch } from 'antd';
import { FolderOpenOutlined, InfoCircleOutlined } from '@ant-design/icons';
import { useExportStore, FileFormat, FileConflictAction, CsvDelimiter, FileEncoding } from '../../stores';
import { save } from '@tauri-apps/plugin-dialog';

const { Option } = Select;

interface FileExportTabProps {
  form: any;
}

const FileExportTab: React.FC<FileExportTabProps> = ({ form }) => {
  const {
    fileConfig,
    setFilePath,
    setFileFormat,
    setFileConflictAction,
    setSheetName,
    setIncludeHeader,
    setApplyStyling,
    setDelimiter,
    setFileEncoding,
  } = useExportStore();

  const handleSelectFile = async () => {
    const extension = fileConfig.fileFormat === FileFormat.Excel ? 'xlsx' : 'csv';
    const filters =
      fileConfig.fileFormat === FileFormat.Excel
        ? [{ name: 'Excel', extensions: ['xlsx'] }]
        : [{ name: 'CSV', extensions: ['csv'] }];

    try {
      const selected = await save({
        filters,
        defaultPath: `export.${extension}`,
      });

      if (selected && typeof selected === 'string') {
        let filePath = selected;
        // Ensure correct extension
        if (!filePath.toLowerCase().endsWith(`.${extension}`)) {
          filePath += `.${extension}`;
        }
        setFilePath(filePath);
        form.setFieldsValue({ filePath });
      }
    } catch (error) {
      console.error('Failed to select file:', error);
    }
  };

  const handleFormatChange = (value: FileFormat) => {
    setFileFormat(value);
    // Clear file path when format changes to avoid extension mismatch
    setFilePath('');
    form.setFieldsValue({ filePath: '' });
  };

  return (
    <div style={{ marginTop: 16 }}>
      <Form form={form} layout="vertical">
        {/* File Format Selection */}
        <Form.Item label="导出格式" required>
          <Radio.Group
            value={fileConfig.fileFormat}
            onChange={(e) => handleFormatChange(e.target.value)}
          >
            <Radio.Button value={FileFormat.Excel}>Excel (.xlsx)</Radio.Button>
            <Radio.Button value={FileFormat.Csv}>CSV</Radio.Button>
          </Radio.Group>
        </Form.Item>

        {/* File Path Selection */}
        <Form.Item
          name="filePath"
          label="保存路径"
          rules={[{ required: true, message: '请选择保存路径' }]}
        >
          <Input
            placeholder="点击右侧按钮选择文件保存路径"
            value={fileConfig.filePath}
            readOnly
            addonAfter={
              <Button type="primary" icon={<FolderOpenOutlined />} onClick={handleSelectFile}>
                选择文件
              </Button>
            }
          />
        </Form.Item>

        {/* Conflict Action */}
        <Form.Item label="文件冲突处理">
          <Radio.Group
            value={fileConfig.conflictAction}
            onChange={(e) => setFileConflictAction(e.target.value)}
          >
            <Tooltip title="如果文件已存在，自动在文件名后添加序号">
              <Radio.Button value={FileConflictAction.Rename}>
                自动重命名
              </Radio.Button>
            </Tooltip>
            <Tooltip title="直接覆盖已存在的文件">
              <Radio.Button value={FileConflictAction.Overwrite}>
                覆盖
              </Radio.Button>
            </Tooltip>
            <Tooltip title="如果文件已存在，取消导出">
              <Radio.Button value={FileConflictAction.Skip}>跳过</Radio.Button>
            </Tooltip>
          </Radio.Group>
        </Form.Item>

        {/* Excel-specific Options */}
        {fileConfig.fileFormat === FileFormat.Excel && (
          <>
            <Form.Item label="Sheet 名称">
              <Input
                placeholder="Sheet1"
                value={fileConfig.sheetName}
                onChange={(e) => setSheetName(e.target.value)}
                maxLength={31}
                showCount
              />
            </Form.Item>

            <Form.Item>
              <Radio.Group
                value={fileConfig.includeHeader}
                onChange={(e) => setIncludeHeader(e.target.value)}
              >
                <Radio value={true}>包含表头</Radio>
                <Radio value={false}>不包含表头</Radio>
              </Radio.Group>
            </Form.Item>

            <Form.Item label="应用样式">
              <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
                <Switch
                  checked={fileConfig.applyStyling}
                  onChange={(checked) => setApplyStyling(checked)}
                  checkedChildren="启用"
                  unCheckedChildren="禁用"
                />
                <Tooltip title="启用后将应用表头样式、斑马纹效果和自动列宽调整">
                  <InfoCircleOutlined style={{ color: '#999' }} />
                </Tooltip>
              </div>
            </Form.Item>

            <Alert
              message="Excel 导出说明"
              description="支持 .xlsx 格式导出。大数据量导出时可能需要较长时间，请耐心等待。启用样式可提升文件可读性。"
              type="info"
              showIcon
              style={{ marginBottom: 16 }}
            />
          </>
        )}

        {/* CSV-specific Options */}
        {fileConfig.fileFormat === FileFormat.Csv && (
          <>
            <Form.Item label="分隔符">
              <Select
                value={fileConfig.delimiter}
                onChange={(value) => setDelimiter(value)}
                style={{ width: 200 }}
              >
                <Option value={CsvDelimiter.Comma}>逗号 (,)</Option>
                <Option value={CsvDelimiter.Semicolon}>分号 (;)</Option>
                <Option value={CsvDelimiter.Tab}>制表符</Option>
              </Select>
            </Form.Item>

            <Form.Item label="文件编码">
              <Select
                value={fileConfig.encoding}
                onChange={(value) => setFileEncoding(value)}
                style={{ width: 200 }}
              >
                <Option value={FileEncoding.Utf8}>UTF-8</Option>
                <Option value={FileEncoding.Gbk}>GBK</Option>
              </Select>
            </Form.Item>

            <Form.Item>
              <Radio.Group
                value={fileConfig.includeHeader}
                onChange={(e) => setIncludeHeader(e.target.value)}
              >
                <Radio value={true}>包含表头</Radio>
                <Radio value={false}>不包含表头</Radio>
              </Radio.Group>
            </Form.Item>

            <Alert
              message="CSV 导出说明"
              description="CSV 文件可用 Excel 或文本编辑器打开。包含特殊字符（如逗号、引号）的字段会自动转义。"
              type="info"
              showIcon
              icon={<InfoCircleOutlined />}
              style={{ marginBottom: 16 }}
            />
          </>
        )}
      </Form>
    </div>
  );
};

export default FileExportTab;
