use crate::*;

#[test]
fn mock_execution_is_deterministic() {
    let runtime = Runtime::new(SandboxConfig::default());
    let module = MockModule::new(vec![Instruction::Const(4), Instruction::Add(6)]);

    let first = runtime.execute(&module).unwrap();
    let second = runtime.execute(&module).unwrap();

    assert_eq!(first, second);
    assert_eq!(first.value, 10);
}

#[test]
fn forbidden_imports_are_rejected_by_default() {
    let runtime = Runtime::new(SandboxConfig::default());
    let module = MockModule::new(vec![Instruction::Const(1)])
        .with_import(Import::new("wasi_snapshot_preview1", "fd_write"));

    assert!(matches!(
        runtime.execute(&module),
        Err(SandboxError::ForbiddenImport { .. })
    ));
}

#[test]
fn gas_exhaustion_stops_execution() {
    let runtime = Runtime::new(SandboxConfig {
        gas_limit: 2,
        ..SandboxConfig::default()
    });
    let module = MockModule::new(vec![
        Instruction::Const(1),
        Instruction::Add(1),
        Instruction::Add(1),
    ]);

    assert!(matches!(
        runtime.execute(&module),
        Err(SandboxError::GasExhausted { .. })
    ));
}

#[test]
fn memory_limit_is_enforced() {
    let runtime = Runtime::new(SandboxConfig {
        memory_limit_bytes: 8,
        ..SandboxConfig::default()
    });
    let module = MockModule::new(vec![Instruction::GrowMemory(16)]);

    assert!(matches!(
        runtime.execute(&module),
        Err(SandboxError::MemoryLimitExceeded { .. })
    ));
}
