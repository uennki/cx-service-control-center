export type ServiceStatus = "running" | "stopped" | "error" | "checking";

export type StatusCheckMode = "process_and_port";

export type OperationType = "refresh" | "start" | "stop" | "restart";

export interface ServiceConfig {
  id: string;
  name: string;
  displayOrder: number;
  host: string;
  port: number;
  processKeyword: string;
  statusCheckMode: StatusCheckMode;
  timeoutSeconds: number;
  workingDirectory: string;
  startCommand: string;
  stopCommand: string;
  restartCommand: string;
  logPath: string;
  autoScroll: boolean;
}

export interface ConfigFieldHelp {
  field: string;
  description: string;
}

export interface ConfigHelp {
  notice: string[];
  fields: ConfigFieldHelp[];
  exampleTemplate: ServiceConfig;
}

export interface ServicesConfigFile {
  schemaVersion: number;
  configHelp: ConfigHelp;
  services: ServiceConfig[];
}

export interface ServiceStatusSnapshot {
  serviceId: string;
  status: ServiceStatus;
  processMatched: boolean;
  portListening: boolean;
  checkedAt: string;
  message?: string;
}

export interface CommandResult {
  success: boolean;
  exitCode: number | null;
  stdout: string;
  stderr: string;
  durationMs: number;
  requestId: string;
}

export interface ExecuteCommandRequest {
  command: string;
  workingDirectory?: string;
  timeoutSeconds: number;
}
