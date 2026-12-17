# os/src/trap/trap.S

.altmacro

.macro SAVE_GP n
    sd x\n, \n*8(sp)
.endm

.macro LOAD_GP n
    ld x\n, \n*8(sp)
.endm

.section .text.trampoline
.globl __alltraps
.globl __restore
.align 2

__alltraps:
    csrrw sp, sscratch, sp

    sd x1, 1*8(sp)

    .set n, 3
    .rept 29
        SAVE_GP %n
        .set n, n+1
    .endr

    csrr t0, sscratch
    sd t0, 2*8(sp)

    csrr t0, sstatus
    csrr t1, sepc
    sd t0, 32*8(sp)
    sd t1, 33*8(sp)

    ld t0, 34*8(sp)
    ld t1, 36*8(sp)
    ld t2, 35*8(sp)

    csrw satp, t0
    sfence.vma

    mv sp, t2

    jr t1

__restore:
    csrw satp, a1
    sfence.vma

    csrw sscratch, a0
    mv sp, a0

    ld t0, 32*8(sp)
    ld t1, 33*8(sp)
    csrw sstatus, t0
    csrw sepc, t1

    ld x1, 1*8(sp)

    .set n, 3
    .rept 29
        LOAD_GP %n
        .set n, n+1
    .endr

    ld sp, 2*8(sp)

    sret