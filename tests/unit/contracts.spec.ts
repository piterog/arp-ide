import { describe, expect, it } from 'vitest'
import {
  isAppError,
  isOperationId,
  isWorkspaceTarget,
  type WorkspaceTarget,
} from '../../src/shared/contracts/poc'

const supported: WorkspaceTarget[] = [
  { phpTarget: '7.0', laravelMajor: null },
  { phpTarget: '8.2', laravelMajor: 10 },
]

describe('contratos tipados da PoC', () => {
  it('aceita somente pares PHP/Laravel presentes no manifesto', () => {
    expect(
      isWorkspaceTarget({ phpTarget: '7.0', laravelMajor: null }, supported),
    ).toBe(true)
    expect(
      isWorkspaceTarget({ phpTarget: '8.2', laravelMajor: 10 }, supported),
    ).toBe(true)
    expect(
      isWorkspaceTarget({ phpTarget: '8.2', laravelMajor: null }, supported),
    ).toBe(false)
    expect(
      isWorkspaceTarget({ phpTarget: '8.2', laravelMajor: 10.5 }, supported),
    ).toBe(false)
    expect(isWorkspaceTarget(null, supported)).toBe(false)
  })

  it('reconhece apenas UUIDs v4 para IDs opacos de operação', () => {
    expect(isOperationId('123e4567-e89b-42d3-a456-426614174000')).toBe(true)
    expect(isOperationId('123e4567-e89b-12d3-a456-426614174000')).toBe(false)
    expect(isOperationId('../workspace')).toBe(false)
  })

  it('valida o envelope estruturado de erro sem aceitar códigos desconhecidos', () => {
    expect(
      isAppError({
        code: 'CANCELLED',
        message: 'Operação cancelada.',
        retryable: false,
        operationId: '123e4567-e89b-42d3-a456-426614174000',
      }),
    ).toBe(true)
    expect(
      isAppError({ code: 'SUCCESS', message: 'ok', retryable: false }),
    ).toBe(false)
    expect(
      isAppError({ code: 'TOOL_FAILED', message: 'erro', retryable: 'yes' }),
    ).toBe(false)
  })
})
