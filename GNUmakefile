.PHONY: all
all: build

OUTDIR = obj-out
ASMSRC = asm
ASMFILES = $(shell find $(ASMSRC)/ -type f -name '*.asm')
OBJFILES = $(patsubst $(ASMSRC)/%.asm,$(OUTDIR)/%.o,$(ASMFILES))

$(OBJFILES): $(OUTDIR)/%.o: $(ASMSRC)/%.asm
	mkdir -p $(dir $@)
	nasm -f elf64 $< -o $@

lib/libentry.a: $(OBJFILES)
	mkdir -p $(dir $@)
	$(HOME)/opt/cross/bin/x86_64-elf-ar -rcs $@ $^

.PHONY: build
build: lib/libentry.a
	cargo build

.PHONY: clean
clean:
	cargo clean
	rm -f os.iso
	rm -rf isodir
	

os.iso: build grub.cfg
	mkdir -p isodir/boot/grub
	cp target/x86_64-none/debug/kernel isodir/boot/
	cp grub.cfg isodir/boot/grub/
	grub-mkrescue -o $@ isodir
	rm -r isodir

run: os.iso
	qemu-system-x86_64 -m 8G -cdrom os.iso -serial stdio
