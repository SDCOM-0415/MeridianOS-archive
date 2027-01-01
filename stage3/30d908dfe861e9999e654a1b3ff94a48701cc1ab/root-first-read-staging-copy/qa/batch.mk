QA_BASE := ../work
QA_STUB := $(QA_BASE)/stub
QA_INPUTS := $(filter-out $(MRD_BOOT_REPLACED) $(BUILD)/obj/src/kernel/partuuid.rs.obj,$(OBJECTS))
QA_OBJS := $(QA_INPUTS) $(MRD_BOOT_SYSTEM) $(MRD_BOOT_CODEC) $(filter-out $(OBJECTS),$(MRD_BOOT_HASH)) $(QA_BASE)/modules.obj $(QA_BASE)/storage.obj $(QA_BASE)/partuuid.obj $(QA_BASE)/reader.obj
$(QA_BASE)/modules.obj: $(QA_BASE)/observe.c $(SHELL_CONFIG) $(VERSION_HEADER)
	$(CLANG) $(ARCH_FLAGS) $(CFLAGS) -I. -DOS_INSTALLED_SELECTION=1 -DOS_INSTALLED_FIRST=1 -Oz -ffunction-sections -fdata-sections -c $< -o $@
$(QA_BASE)/storage.obj: $(QA_STUB)/src/arch/x86_64/virtio_blk.c $(SHELL_CONFIG) $(VERSION_HEADER)
	$(CLANG) $(ARCH_FLAGS) $(CFLAGS) -DOS_INSTALLED_SELECTION=1 -DOS_INSTALLED_FIRST=1 -ffunction-sections -fdata-sections -c $< -o $@
$(QA_BASE)/partuuid.obj: src/kernel/partuuid.rs
	$(RUSTC) $(RUST_KERNEL_FLAGS) --target x86_64-unknown-uefi -C no-redzone=yes --cfg os_installed_broker $< -o $@
$(QA_BASE)/reader.obj: $(QA_STUB)/src/boot/installed/reader.rs $(MRD_BOOT_CODEC) $(MRD_PROGRAM_FILES) mrd-program-force
	$(mrd_program_pins) $(RUSTC) $(RUST_KERNEL_FLAGS) --target x86_64-unknown-uefi -C no-redzone=yes --cfg os_installed_selection --extern meridian_installed_root=$(MRD_BOOT_CODEC) $< -o $@
$(QA_BASE)/%/record.obj: $(QA_BASE)/%/record.c
	$(CLANG) $(ARCH_FLAGS) $(CFLAGS) -c $< -o $@
$(QA_BASE)/%/BOOTX64.EFI: private override OBJECTS := $(QA_OBJS)
$(QA_BASE)/%/BOOTX64.EFI: $(QA_BASE)/%/record.obj $(QA_OBJS)
	$(call mrd_link_kernel,$(@D),$< /opt:ref)
$(QA_BASE)/%/bios-kernel.inc: $(QA_BASE)/%/BOOTX64.EFI $(TOOLS)/scripts/bios_image.py
	$(PYTHON) -B $(TOOLS)/scripts/bios_image.py layout $< $@
$(QA_BASE)/%/stage2.bin: $(QA_BASE)/%/bios-kernel.inc
	$(NASM) -f bin -Wall -Werror -I$(@D)/ src/boot/bios/stage2.asm -o $@
$(QA_BASE)/%/bios.img: $(QA_BASE)/%/BOOTX64.EFI $(QA_BASE)/%/stage2.bin $(BIOS_MBR) $(TOOLS)/scripts/bios_image.py
	$(PYTHON) -B $(TOOLS)/scripts/bios_image.py image $< $(BIOS_MBR) $(@D)/stage2.bin $@
.PHONY: rootqa
.SECONDARY:
rootqa: $(foreach l,A B,$(QA_BASE)/$(l)/BOOTX64.EFI $(QA_BASE)/$(l)/bios.img)
