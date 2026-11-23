    .altmacro
    .macro SAVE_GP n
        sd x\n, \n*8(sp)
    .endm
    .macro LOAD_GP n
        ld x\n, \n*8(sp)
    .endm

    .section .text
    .globl trap_entry
    .align 4
trap_entry:
    csrrw sp, sscratch, sp      # sp ← 内核陷阱栈，sscratch ← 用户 sp
    addi  sp, sp, -34*8         # 在陷阱栈上分配 TrapContext
    sd    x1, 1*8(sp)           # ra
    sd    x3, 3*8(sp)           # gp
    .set  n, 5                  # 保存 x5~x31（跳过 x2 sp 和 x4 tp）
    .rept 27
        SAVE_GP %n
        .set n, n+1
    .endr
    csrr  t0, sscratch
    sd    t0, 2*8(sp)           # 把用户 sp 存进第 3 个槽
    csrr  t1, sepc
    sd    t1, 32*8(sp)          # sepc 存在偏移 32*8
    mv    a0, sp
    call  trap_handler          # a0 = &mut TrapContext

    ld    t1, 32*8(sp)
    csrw  sepc, t1
    ld    t0, 2*8(sp)
    csrw  sscratch, t0
    ld    x1, 1*8(sp)
    ld    x3, 3*8(sp)
    .set  n, 5
    .rept 27
        LOAD_GP %n
        .set n, n+1
    .endr
    addi  sp, sp, 34*8           # 回到陷阱栈顶
    csrrw sp, sscratch, sp       # sp ← 用户 sp，sscratch ← 陷阱栈顶
    sret
