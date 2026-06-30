import { useMemo, useState } from "react";
import { useI18n } from "../lib/i18n";
import type { StartupItemPayload } from "../stores/startupStore";

type StartupEditorProps = {
  open: boolean;
  onCancel: () => void;
  onSubmit: (payload: StartupItemPayload) => Promise<void>;
};

type FormState = StartupItemPayload & {
  argsText: string;
  environmentText: string;
};

const initialForm: FormState = {
  name: "",
  source: "registry_run",
  scope: "user",
  targetPath: "",
  args: [],
  argsText: "",
  workingDirectory: "",
  environment: {},
  environmentText: "",
  launchMode: "default",
  enabled: true,
  delaySeconds: 0,
};

export function StartupEditor({ open, onCancel, onSubmit }: StartupEditorProps) {
  const text = useI18n();
  const [form, setForm] = useState<FormState>(initialForm);
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const usesTemplate = useMemo(
    () =>
      form.launchMode === "template" ||
      form.workingDirectory.trim().length > 0 ||
      form.environmentText.trim().length > 0 ||
      form.delaySeconds > 0,
    [form.delaySeconds, form.environmentText, form.launchMode, form.workingDirectory],
  );

  if (!open) {
    return null;
  }

  async function handleSubmit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setError(null);
    setSubmitting(true);
    try {
      const payload: StartupItemPayload = {
        name: form.name.trim(),
        source: form.source,
        scope: form.scope,
        targetPath: form.targetPath.trim(),
        args: splitArgs(form.argsText),
        workingDirectory: form.workingDirectory.trim(),
        environment: parseEnvironment(form.environmentText),
        launchMode: usesTemplate ? "template" : "default",
        enabled: form.enabled,
        delaySeconds: Math.max(0, Math.floor(form.delaySeconds || 0)),
      };
      await onSubmit(payload);
      setForm(initialForm);
    } catch (error) {
      setError(error instanceof Error ? error.message : String(error));
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="dialog-backdrop" role="presentation">
      <form
        aria-modal="true"
        className="dialog editor-dialog"
        onSubmit={handleSubmit}
        role="dialog"
      >
        <h2>{text.editor.addTitle}</h2>
        <label className="form-field">
          <span>{text.editor.name}</span>
          <input
            onChange={(event) => setForm({ ...form, name: event.target.value })}
            required
            value={form.name}
          />
        </label>
        <label className="form-field">
          <span>{text.editor.source}</span>
          <select
            onChange={(event) =>
              setForm({
                ...form,
                source: event.target.value as StartupItemPayload["source"],
              })
            }
            value={form.source}
          >
            <option value="registry_run">{text.sources.registryRun}</option>
            <option value="registry_run_once">{text.sources.registryRunOnce}</option>
            <option value="startup_folder">{text.sources.startupFolder}</option>
          </select>
        </label>
        <label className="form-field">
          <span>{text.editor.scope}</span>
          <select
            onChange={(event) =>
              setForm({
                ...form,
                scope: event.target.value as StartupItemPayload["scope"],
              })
            }
            value={form.scope}
          >
            <option value="user">{text.editor.currentUser}</option>
            <option value="machine">{text.editor.allUsers}</option>
          </select>
        </label>
        <label className="form-field">
          <span>{text.editor.executablePath}</span>
          <input
            onChange={(event) => setForm({ ...form, targetPath: event.target.value })}
            placeholder="C:\\Program Files\\App\\App.exe"
            required
            value={form.targetPath}
          />
        </label>
        <label className="form-field">
          <span>{text.editor.arguments}</span>
          <input
            onChange={(event) => setForm({ ...form, argsText: event.target.value })}
            placeholder='--flag "value with spaces"'
            value={form.argsText}
          />
        </label>
        <label className="form-field">
          <span>{text.editor.workingDirectory}</span>
          <input
            onChange={(event) => setForm({ ...form, workingDirectory: event.target.value })}
            placeholder={text.editor.optional}
            value={form.workingDirectory}
          />
        </label>
        <label className="form-field">
          <span>{text.editor.environment}</span>
          <textarea
            onChange={(event) => setForm({ ...form, environmentText: event.target.value })}
            placeholder={text.editor.environmentPlaceholder}
            rows={3}
            value={form.environmentText}
          />
        </label>
        <label className="form-field">
          <span>{text.editor.delaySeconds}</span>
          <input
            min={0}
            onChange={(event) => setForm({ ...form, delaySeconds: Number(event.target.value) })}
            type="number"
            value={form.delaySeconds}
          />
        </label>
        <div className="form-inline">
          <label>
            <input
              checked={form.launchMode === "template"}
              onChange={(event) =>
                setForm({ ...form, launchMode: event.target.checked ? "template" : "default" })
              }
              type="checkbox"
            />
            {text.editor.restrictedTemplate}
          </label>
          <label>
            <input
              checked={form.enabled}
              onChange={(event) => setForm({ ...form, enabled: event.target.checked })}
              type="checkbox"
            />
            {text.editor.enabled}
          </label>
        </div>
        {error && <div className="form-error">{error}</div>}
        <div className="dialog-actions">
          <button disabled={submitting} onClick={onCancel} type="button">
            {text.common.cancel}
          </button>
          <button className="primary-button" disabled={submitting} type="submit">
            {text.editor.add}
          </button>
        </div>
      </form>
    </div>
  );
}

function splitArgs(value: string) {
  const args: string[] = [];
  let current = "";
  let quoted = false;

  for (const char of value.trim()) {
    if (char === '"') {
      quoted = !quoted;
      continue;
    }
    if (/\s/.test(char) && !quoted) {
      if (current) {
        args.push(current);
        current = "";
      }
      continue;
    }
    current += char;
  }

  if (current) {
    args.push(current);
  }
  return args;
}

function parseEnvironment(value: string) {
  return value
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
    .reduce<Record<string, string>>((environment, line) => {
      const separator = line.indexOf("=");
      if (separator > 0) {
        environment[line.slice(0, separator).trim()] = line.slice(separator + 1).trim();
      }
      return environment;
    }, {});
}
