import React, { useRef, useCallback } from 'react';
import { useSqlInputStore } from '../../stores';
import './SqlEditor.css';

const SqlEditor: React.FC = () => {
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const { currentSql, setSql } = useSqlInputStore();

  const handleChange = useCallback(
    (e: React.ChangeEvent<HTMLTextAreaElement>) => {
      setSql(e.target.value);
    },
    [setSql]
  );

  const handleKeyDown = useCallback(
    (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
      // Tab key handling - insert spaces instead of changing focus
      if (e.key === 'Tab') {
        e.preventDefault();
        const textarea = textareaRef.current;
        if (!textarea) return;

        const start = textarea.selectionStart;
        const end = textarea.selectionEnd;
        const value = textarea.value;
        const indent = '  '; // 2 spaces

        if (start === end) {
          // No selection, just insert spaces at cursor
          const newValue = value.substring(0, start) + indent + value.substring(end);
          setSql(newValue);
          // Set cursor position after the inserted spaces
          setTimeout(() => {
            textarea.selectionStart = textarea.selectionEnd = start + indent.length;
          }, 0);
        } else {
          // Multi-line selection, indent all selected lines
          const selectedText = value.substring(start, end);
          const lines = selectedText.split('\n');
          const indentedLines = lines.map((line) => indent + line);
          const newValue =
            value.substring(0, start) + indentedLines.join('\n') + value.substring(end);
          setSql(newValue);
          // Adjust selection to include the new indentation
          setTimeout(() => {
            const newEnd = start + indentedLines.join('\n').length;
            textarea.selectionStart = start;
            textarea.selectionEnd = newEnd;
          }, 0);
        }
      }
    },
    [setSql]
  );

  return (
    <div className="sql-editor">
      <textarea
        ref={textareaRef}
        className="sql-editor-textarea"
        value={currentSql}
        onChange={handleChange}
        onKeyDown={handleKeyDown}
        placeholder="请输入SQL查询语句..."
        spellCheck={false}
      />
    </div>
  );
};

export default SqlEditor;
