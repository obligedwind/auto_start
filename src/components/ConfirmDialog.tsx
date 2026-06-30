import { useI18n } from "../lib/i18n";

type ConfirmDialogProps = {
  open: boolean;
  title: string;
  message: string;
  onCancel: () => void;
  onConfirm: () => void;
};

export function ConfirmDialog({
  open,
  title,
  message,
  onCancel,
  onConfirm,
}: ConfirmDialogProps) {
  const text = useI18n();

  if (!open) {
    return null;
  }

  return (
    <div className="dialog-backdrop" role="presentation">
      <div aria-modal="true" className="dialog" role="dialog">
        <h2>{title}</h2>
        <p>{message}</p>
        <div className="dialog-actions">
          <button onClick={onCancel} type="button">
            {text.common.cancel}
          </button>
          <button className="danger-button" onClick={onConfirm} type="button">
            {text.common.confirm}
          </button>
        </div>
      </div>
    </div>
  );
}
