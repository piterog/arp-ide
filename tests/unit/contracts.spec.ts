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

it('separa análise pendente de alvo válido e rejeita origens ou gerações inválidas', async () => {
  const contracts = await import('../../src/shared/contracts/poc')
  const isAnalysis = Reflect.get(contracts, 'isAnalysis') as (
    entry: unknown,
    pairs: WorkspaceTarget[],
  ) => boolean
  const pending = { state: 'pending', reason: 'missing', generation: 0 }
  const defined = {
    state: 'defined',
    source: 'platform',
    target: supported[0],
    generation: 0,
  }
  expect(isAnalysis(pending, supported)).toBe(true)
  expect(isAnalysis(defined, supported)).toBe(true)
  for (const invalid of [
    { ...defined, generation: -1 },
    { ...defined, generation: 1.5 },
    { ...defined, source: 'environment' },
    { ...defined, target: { phpTarget: '5.6', laravelMajor: null } },
    { ...pending, reason: 'other' },
    { ...pending, target: supported[0] },
    { ...pending, suggestion: '5.6' },
  ]) {
    expect(isAnalysis(invalid, supported)).toBe(false)
  }
})
