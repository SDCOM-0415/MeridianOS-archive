    .text
    .globl probe_fp_load
probe_fp_load:
    fninit
    shll $10,%esi
    leal 0x037f(%rsi),%eax
    subq $8,%rsp
    movl %eax,(%rsp)
    fldcw (%rsp)
    fld1
    fldl2t
    fldl2e
    fldpi
    fldlg2
    fldln2
    fldz
    fld1
    leal 0x1f80(,%rsi,8),%eax
    movl %eax,(%rsp)
    ldmxcsr (%rsp)
    addq $8,%rsp
    .irp i,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15
      movdqu 16*\i(%rdi),%xmm\i
    .endr
    ret
    .globl probe_fp_save
probe_fp_save:
    fxsave64 (%rdi)
    ret
    .globl probe_fp_restore
probe_fp_restore:
    fninit
    fxrstor64 (%rdi)
    ret
    .section .note.GNU-stack,"",@progbits
