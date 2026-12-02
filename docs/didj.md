# LeapFrog Didj

The Didj (2008, codename "Lightning") is a handheld built on the LF1000, LeapFrog's version of the MagicEyes
Pollux VR3520F: an ARM926EJ-S at 393 MHz with 32 MB of SDRAM, a 320x240 LCD, a 3D engine, and 256 MB of
internal NAND. It runs Linux 2.6.20 with LeapFrog's Brio libraries; games come on NAND cartridges.

**Status: boots to the menu; the start-up screens show (health warning, copyright, the "didj" logo video).**
The menu itself is drawn by the 3D engine, not modelled yet, so it shows black. `crates/ribbit-didj` holds the
formats, the NAND image, and the machine: ARM926EJ-S, NAND, timers, DMA (sound), and the MLC display compositor.

Tags: VERIFIED = checked on the firmware files or the GPL source; UNKNOWN = not known yet.

## Sources

- LeapFrog's GPL release, mirrored as [opendidj](https://github.com/BackupTheBerlios/opendidj): the kernel
  (`linux-2.6.20-lf1000`), lightning-boot, uniboot, u-boot. The packaged kernel is "Linux-2.6.20.1-leapfrog",
  the same version.
- [lightning-boot-2.0](https://github.com/Reggi3/lightning-boot-2.0) (a later version of the bootloader).
- eLinux.org's Didj pages (partition map).
- MAME's `magiceyes_pollux_vr3520f` driver (a skeleton).
- The firmware 1.35.2.4222 packages from LeapFrog's server (`digitalcontent.leapfrog.com/packages/DIDJ/`).

Ribbit keeps these sources in `local/didj-src/` (git-ignored) and the packages in `didj/` (git-ignored).

## Real hardware (VERIFIED: kernel logs and shell output from real Didjs, over UART and telnet)

Gathered 2026-11-07. What changed Ribbit:

- **Board ID 3** (LF1000_BOARD_DIDJ; EP1 in the 2.6.20 sources). Three real serials, 00000E0300CF058C,
  00000E0300F6CF52, 00000E0300EF70C0; init.d/mass_storage requires digits 7-8 = `board_id`. Ribbit read 0
  (the prototype "ALPHA"), so the kernel took the prototype's paths: headphone jack inverted (pin B10 low
  read as headphones in), backlight range [140,511] instead of [0,511], LCD reset pin, CS42L52 speaker
  and mixer settings, DAC power pin. Now port B pins 27-31 read 3 (machine.rs BOARD_ID).
- **Internal NAND ID 0x2C 0xDA** ("ST Micro NAND 256MiB 3,3V 8-bit" in LeapFrog's kernel). Ribbit
  guessed Samsung 0xEC. The bytes after them are still UNKNOWN.
- **/Didj is FAT32** with the geometry above (Brio partition).

What it confirmed (no change): the 12 MTD partitions and sizes (cat /proc/mtd: uniboot 128 KiB,
Atomic_Boot_Flags, Manufacturing_Data, Kernel0/1 2 MiB, Linux_RFS0/1 14 MiB, Brio 222 MiB, EXT empty
"out of reach", Cartridge 64 MiB with 16 KiB blocks, ubi_Brio, ubi_Cartridge with 15 KiB LEBs); cartridge
type 7 with ECC off and ID 0x98 0x76; CPU ID 0x41069265; `mem=18M ... root=31:04 ... ubi.mtd=Brio
ubi.mtd=prg_Brio ubi.mtd=Cartridge ubi.mtd=EXT ubi.mtd=prg_EXT`; PLL0 register 0x00DF2100 (27 MHz x 801
/ 55 = 393.218 MHz); audio 32000 Hz from CLKGEN0 0x2F0 (PLL0 / 48, 256 fs); the stock kernel
"2.6.20.1-leapfrog (gstanfield@lightning-release) #9 Wed Apr 22 15:32:34 PDT 2009"; UBI numbers; mass
storage with 2 LUNs (Brio and the cartridge) and the serial number; vendor command 0xC3 (battery, RTC,
needs_repair).

Other facts, not modelled:

- Boot ROM UART boot: pulling NAND pin D5 low (boot mode 00) makes the CPU take a payload of at most
  16 KiB over UART (lightning-boot's UART build fits); the console stays dark. From NAND, uniboot's
  partition is 128 KiB. Boot flags (/flags/rootfs RFS0/RFS1, needs_repair) live in Atomic_Boot_Flags; an
  update writes the other Kernel/RFS pair and then switches the flag.
- The tune-up screen comes from fsck.vfat on /Didj at every start (needs_repair); a badly corrupted FAT
  (long names) can make that start take up to an hour on real hardware. Mass storage writes ran about
  5 KB/s for them with a GUI copy; mounting with noatime and syncing was much faster.
- Real NANDs have factory bad blocks (one console: block 655 at 0x051E0000) and bit flips UBI scrubs.
- With power on the cartridge's UART VCC the console stays powered after DC is pulled. The kernel resets
  the clock to before 2000 after a power loss (no battery-backed RTC).
- `/sys/devices/platform/lf1000-clock/cpu_clock_in_hz` sets the CPU clock (532.5 MHz panicked their
  kernel; lf1000_oscvco_set logs "changing pll 0, old=0x00DF2100").
- A kernel needing about 250 KB more RAM stops Ni Hao Kai-Lan from starting: AppManager has only about
  3.7 MB free at start (mem=18M). Their USB networking kernel (g_ether, 192.168.2.63, telnet) works on
  lf1000_udc (ep2-bulk OUT, ep1-bulk IN).
- With no NAND on a cartridge that pulls detect low, READ ID gives 0xA9 0xA9 ("No NAND device found!!!").

## A real console's NAND, and firmware of one's own (Ribbit, 2026-11-07)

- **A NAND dump** in the firmware folder is used instead of the packages: `didj.nand`, or `mtd0` to `mtd7` (any
  extension) put end to end, which tile the whole chip (mtd8 EXT is empty; mtd9 and on are the cartridge and
  UBI's gluebi views). 268435456 bytes (data only: Ribbit adds its ECC) or 276824064 (`nanddump -o`, spare areas
  and bad-block marks kept). `ribbit_didj::nand_dump_in`, `Nand::from_dump`. VERIFIED: a raw dump made by the
  didjnand example boots (kernel, root file system; an empty Brio is set up by the console as on hardware).
  The library still lists the Didj from its firmware package, so keep that package in the folder.
- **Own builds:** a loose `lightning-boot.bin`, `bootflags.jffs2`, `kernel.bin` or `erootfs.jffs2` in the firmware
  folder replaces the packaged one, for trying a bootloader, kernel or root file system before flashing a console.
- **Cartridges installed like downloads:** cartridge dumps in `<firmware folder>/Installed/` go onto /Didj under
  ProgramFiles (`ribbit_didj::installed_carts`, `cart::files`). A cartridge holds the same application package as a
  download (Clone Wars: `JDI/meta.inf`, Type="Application", 6548 files), and the menu takes /Didj/ProgramFiles
  apps as downloaded games (JetPack Heroes, POW). VERIFIED: Clone Wars lands beside POW on the built volume and
  the console boots to the menu; seeing it in My Games is UNVERIFIED (autostart needs a set-up console).
- How the console creates and keeps its UBI and FAT: [didj-ubi.md](didj-ubi.md).

## Boot chain (VERIFIED by running the packaged files, except where marked)

1. The LF1000 loads the start of NAND into SDRAM at address 0 and runs it. The packaged lightning-boot.bin
   starts with a bootstrap that reads NAND 0x800-0x1FFFF to SDRAM 0x800 itself (seen in the binary; in the
   opendidj source that call is commented out), so the hardware needs to load only the first 0x800 bytes, as the
   README says. How SDRAM is set up first is UNKNOWN. Ribbit copies the whole first block.
2. lightning-boot latches the power on (Alive GPIO VDDPWRON), reads the board and cartridge IDs from GPIO
   pins into a scratch register, and reads the boot flags (JFFS2 in Atomic_Boot_Flags) to pick Kernel0/RFS0
   or Kernel1/RFS1. It shows `bootsplash.rgb`, loads `uImage` with its 64-byte header at 0x8000 - 64, builds
   ATAGs (CORE, MEM, CMDLINE) and jumps to the entry point (0x8000).
3. The kernel mounts the root file system (JFFS2) and the Brio partition. Brio's AppManager then runs the
   menu and games.

The packaged lightning-boot prints nothing on the UART (no `DEBUG`). It checks the battery on ADC channel 2
(mV = 1957 * reading / 256 + 190, at least 4400) and waits for PWRMODE's CHGPLL bit to clear.

## Boot log (Ribbit, firmware 1.35.2.4222)

`cargo run --release -p ribbit-didj --example didjboot -- didj 15000` (15 billion cycles, about 3 minutes)
prints the UART and the registers the software touched that have no model yet. The kernel reports:

- "Linux version 2.6.20.1-leapfrog (gstanfield@lightning-release) (gcc version 4.1.1) #9 Wed Apr 22 15:32:34
  PDT 2009", CPU ID 0x41069265, PLL0 393.218 MHz, PLL1 147 MHz, timers 4.593 MHz (PLL1 / 32), HZ 100.
- Command line: `mem=18M init=/sbin/init console=ttyS0,115200 root=31:04 ro rootflags=noatime
  rootfstype=jffs2 ubi.mtd=Brio ubi.mtd=prg_Brio ubi.mtd=Cartridge ubi.mtd=EXT ubi.mtd=prg_EXT`.
- The NAND driver uses Linux's software ECC (3 bytes per 256 in spare bytes 40-63; HWECC is off in
  lf1000_defconfig). With erased spare bytes JFFS2 sees flipped bits, so Ribbit's image carries that ECC.
- It expects LCD chip ID 0x96 over SPI0 and an audio codec on I2C; Ribbit answers neither yet.

What it took to get past the kernel (each a hardware behaviour Linux relies on):

- MMU access permissions and alignment faults (ARM926EJ-S). Without permission faults, writes to
  copy-on-write pages went straight into shared pages and corrupted the slab allocator (oops in
  `cache_alloc_refill`, NULL at 0x4). Linux runs with c1's A bit set, so unaligned accesses fault too.
- MLC dirty flags: software sets MLCCONTROLT bit 3 or a layer's control bit 4 (0x24, 0x58, 0x7C) and waits
  for the hardware to clear it at the next frame. Ribbit clears them once per frame (60 Hz, GUESS).
- UART0 "transmit empty" interrupt (IRQ 10; INTSTATUSREG 0x18: pending bits 0-3, write 1 to clear, enables
  bits 4-7). The kernel's printk polls, but user space's console writes wait for this interrupt, so `rcS`
  hung on its first `echo` without it.

- Cartridge detect: GPIO port A pin 18, low when a cartridge is in (nand.h `NAND_CART_DETECT_LEVEL`;
  `launch_main` reads it with `gpio-control /dev/gpio invalue 0 18`). Reading low, the kernel probed the
  internal NAND as a cartridge and `launch_main` stopped at REINSERT_CART_STATE. Ribbit reads it high
  (empty slot): "lf1000-mtd: cartridge not inserted".
- UART0 receive: RX byte at 0x12, data ready in TRSTATUS bit 0 / FSR bits 0-3, interrupt pending bit 1 and
  enable bit 5 of 0x18 (8250-lf1000.c). `didjboot` types commands into the shell with it.

- DMA (dma.c): 8 channels 0x80 apart from 0xC0000000, each with a command queue at +0x10 (CMDSPACE 0x2C
  = free slots; size GUESS 7); IRQ 3. Audio goes out in 4 KiB fragments to PCM out (request 24), so
  Ribbit paces those at 4 bytes per sample at 32000 Hz. Before this AppManager stopped at "HW is not
  busy, but fifo is not empty".
- /dev/dsp (VERIFIED in the kernel source, i2s/main.c): 32000 Hz stereo S16_LE only; SPEED, CHANNELS and
  SETFMT answer 32000, 2 and S16_LE whatever is asked. 8 fragments of 4096 bytes (256 ms); a blocking
  write takes at most one fragment. Every cart that was run asks 32000 (Brio's mixer resamples its own
  content, so e.g. Sonic's 32000 Hz clips play through it). Brio fills all 8 fragments, so a sound
  reaches the speaker about 1/4 s after the program makes it: in Ribbit's Original, a Nicktoons menu
  move shows 2 frames (80 ms) after the button, its sound 235-260 ms after the picture (2026-11-12).
  GUESS: that is the "1/4 s input lag" players report on Nicktoons.
- GA3D, the 3D engine (0xC001A000, mapped to user space by /dev/ga3d, driven by the closed
  libopengles_lite.so): see "3D engine" below.

Now: BusyBox init runs `/etc/init.d/rcS`, which mounts the Brio volume Ribbit built (below) as `/Didj`,
starts monitord and `launch_main`, and gives a `#` shell on ttyS0. `launch_main` starts AppManager, which
loads the menu (`BLT/BLT.so`), plays the splash (VideoTask, the logo animation) with its sounds (heard
in `DIDJ_WAV`: about 13 s), leaves the splash state and waits for input ("Screen brightness set for low
power"). The menu shows its first-start "Select your Country" screen (drawn by the 3D engine).

Known gaps: no LCD (SPI0 ID 0x96) or audio codec (I2C0) yet.

Buttons: GPIO port C pins, low while pressed (lf1000-keypad.c): left 0, right 1, up 2, down 3, R 4,
L 7, A 8, B 9, menu 10, hint 11, pause 12, brightness 13 (L/R swapped on boards before EP1). The driver
uses *level* interrupts: it waits for low level, and after 4 interrupts in a row (its debounce; the
level keeps re-setting the flag after each clear) reports the press and switches the pin to high
level for the release. GPIO ports A-C sit 0x40 apart from 0xC000A000: DETMODE0/1 (2 bits a pin:
low, high, falling, rising), INTENB 0x10, DET 0x14 (write 1 to clear), PAD 0x18; IRQ 13.
Headphones are port B pin 10 (not modelled; reads low).

`didjboot` options (environment): `DIDJ_KEYS="50000:RIGHT 60000:A"` holds a button for 30 million
cycles at that many million cycles; `DIDJ_TYPE=$'ps\nls /Didj'` types one line at each new shell prompt;
`DIDJ_WAV=<file>` saves the sound sent to PCM out; `DIDJ_NAND=<file>` saves the Brio partition (pages with spare bytes); `DIDJ_NO_BRIO=1` leaves Brio
erased (the console then formats it itself); `DIDJ_DUMP=<file>` saves SDRAM.

## Brio partition (VERIFIED: what the kernel and rcS write to an empty one, in Ribbit)

- UBI version 1: EC header at byte 0 of each 128 KiB block, VID header at 512 (512-byte subpages), data
  from 2048, so a LEB is 129024 bytes. 1776 blocks: 2 for the layout volume, 1 for wear-levelling,
  17 (1%) for bad blocks, 1756 for the one user volume, id 0, dynamic, named `ubi_Brio`
  (`ubimkvol --maxavsize`). Volume table: 128 records of 172 bytes.
- In it, through gluebi/mtdblock, FAT16 from `mkfs.vfat -n Didj -S 512`: 442512 sectors, 8 per cluster,
  1 reserved, 2 FATs of 216 sectors, 512 root entries, boot sector OEM "mkdosfs", the label also as the
  root's first entry.
- A real console's volume is FAT32 instead (VERIFIED: `fsck.vfat -nv /dev/mtdblock9` on a Didj, see
  "Real hardware" below): OEM "MSDOS5.0", 4 sectors per cluster, 38 reserved, 2 FATs of 861 sectors, data
  at sector 1760, 110188 clusters, 63/255 geometry, 0 hidden, 442512 sectors. Since 2026-11-07 Ribbit
  formats new images like that (brio.rs; FSInfo at 1, backup boot sector at 6 and the label "DIDJ" are
  GUESSES); older saves keep their FAT16 volume. Mounted by rcS as vfat
  rw,noatime,fmask=0022,dmask=0022,codepage=cp437,iocharset=iso8859-1 (VERIFIED, real console).
- UBI on a real stock console matches Ribbit's numbers (VERIFIED: its attach log): 1776 good PEBs,
  0 available, 17 reserved for bad PEBs, 1 internal + 1 user volume, VID header 512, data offset 2048.
- Ribbit builds this (crates/ribbit-didj/src/ubi.rs, brio.rs; FAT writing in ribbit-core fatfs.rs)
  and installs every package that isn't raw firmware: system packages and the avatar under
  `/Didj/Base/<folder>`, applications under `/Didj/<folder>` (GUESS). Each package is copied whole,
  meta.inf and .md5 lists too (what LeapFrog Connect copies is UNKNOWN).

## Root file system (VERIFIED: erootfs.jffs2 in 1.35.2.4222)

- `/etc/ubi/ubi.config`: `Brio:/Didj:Didj prg_Brio:/opt/Didj:Didj Cartridge:/Cart:Cartridge
  EXT:/opt/mfg:MFG_PAYLOAD prg_EXT:/opt/prg_mfg:MFG_PAYLOAD` (MTD, mount point, FAT label).
- `/etc/init.d/ubi`: each UBI device gets one volume, id 0, named `ubi_<MTD>` (`ubimkvol --maxavsize`),
  used through its MTD block device as FAT (`mkfs.vfat -n <label> -S 512`, mounted `vfat`).
- `/usr/bin/launch_main` runs `AppManager` (or `/flags/main_app`) from PATH
  `/Cart/Base/Brio/bin:/Didj/Base/Brio/bin/:/Didj/Base/bin/`; libraries come from
  `/Didj/Base/Brio/lib/:/Didj/Base/lib/`. So the system packages (meta.inf `Type="System"`,
  `Name="Base_<dir>"`) unpack under `/Didj/Base/` (Base_bin holds `bin/AppManager`). Other package
  types go to the folder libLightningJSON's CPkgPathBase pairs with them (two lists in the same order:
  System, Application, Avatar, CYODataset, MicroDownload / Base, ProgramFiles, Data/Avatars, Data/CYO,
  Data/MDL). So JetPack Heroes (`Type="Application"`, `POW/`) unpacks under `/Didj/ProgramFiles/`
  (VERIFIED in Ribbit 2026-10-29: in `/Didj/POW` the menu showed it as "GAME NOT DOWNLOADED"; in
  ProgramFiles it starts). The Data/ ones are UNVERIFIED (no such package tried).

## Internal NAND (VERIFIED: kernel source and packages)

There are 2048 erase blocks of 128 KiB. Each block has 64 pages of 2 KiB plus 64 spare bytes. A block is bad
when spare byte 0 of its page 0 or 1 isn't 0xFF. lightning-boot runs the controller's BCH decoder but ignores
its error flag. Whether the kernel checks ECC is UNKNOWN.

| Offset     | Partition          | Size      | Contents (Ribbit's built image)              |
|------------|--------------------|-----------|----------------------------------------------|
| 0x00000000 | LF1000_uniboot     | 128 KiB   | lightning-boot.bin                           |
| 0x00020000 | Atomic_Boot_Flags  | 896 KiB   | bootflags.jffs2                              |
| 0x00100000 | Manufacturing_Data | 1 MiB     | erased (real contents UNKNOWN)               |
| 0x00200000 | Kernel0            | 2 MiB     | kernel.bin                                   |
| 0x00400000 | Linux_RFS0         | 14 MiB    | erootfs.jffs2                                |
| 0x01200000 | Kernel1            | 2 MiB     | kernel.bin                                   |
| 0x01400000 | Linux_RFS1         | 14 MiB    | erootfs.jffs2                                |
| 0x02200000 | Brio               | 222 MiB   | UBI + FAT32 with the other packages          |

`kernel.bin` uses lightning-boot's "table file system". Its first block is a summary: `0x12345678`, a file
count, then a 64-byte name and a block count for each file. The files follow block by block, skipping bad
blocks. In 1.35.2.4222 the files are `bootsplash.rgb` (2 blocks) and `uImage` (7 blocks, 862824 bytes).

Build and check the image: `cargo run -p ribbit-didj --example didjnand -- didj [out.nand]`.

## Packages (VERIFIED: 1.35.2.4222)

A `.lfp` is a plain zip with a `meta.inf` (`Device="Didj"`). IDs are `DIDJ-0x000E....` for system packages and
`DIDJ-0x000F....` for games.

- Ribbit takes the `.lfp` files in the firmware folder and its subfolders, and those in `bios.didj`. A renamed
  file ("JetPack Heroes.lfp") is known by its meta.inf `PackageID` (`package::identify`).
- The last number is a version, and only the newest of a product is installed, except for micromods
  (`Type="MicroDownload"`, `MDLType` Cinematic/Clothing/...): there it numbers the items of a game's product
  (DIDJ-0x000F0012-000012 "The Play", -000015 "Happy Ending": Tinker Bell), and every one is installed, under
  `/Didj/Data/MDL/<its folder>` (VERIFIED 2026-10-31: 189 micromods from players' archive, products
  0x000F0001-0x000F0012, all listed there in Ribbit). The menu shows them: My Didj > My Stuff > JetPack Heroes
  > Micromods lists Diamond Key, Fire key, Heart Key... (VERIFIED, set-up console built with them).

| ID         | Name                    | Contents                                         |
|------------|-------------------------|--------------------------------------------------|
| 0x000E0002 | Didj Device Bootstrap   | lightning-boot.bin, bootflags.jffs2              |
| 0x000E0003 | Didj Device Firmware    | kernel.bin, erootfs.jffs2                        |
| 0x000E0004 | Brio 1.35.0.4182        | Brio libraries (`lib/lib*MPI.so`)                |
| 0x000E0005 | Base_Fonts              | TrueType fonts                                   |
| 0x000E0006 | Base_LocalizedAudio     | Ogg Vorbis voice clips                           |
| 0x000E0007 | Base_Tutorials          | tutorial data and audio                          |
| 0x000E0008 | Base_UniversialArt      | shared images                                    |
| 0x000E0009 | Base_UniversialAudio    | shared sounds                                    |
| 0x000E000A | Base_bin                | AppManager, bad-word lists                       |
| 0x000E000B | Base_lib                | libLightning*.so, tutorial apps                  |
| 0x000E000C | BLT                     | the menu's screens                               |
| 0x000E0010 | AstroGuyHelmet          | an avatar                                        |
| 0x000F0001 | JetPack Heroes 1.3.1.0  | the built-in game                                |

Ribbit needs the system packages above (0x000E0002-0x000E000C, `package::NEEDED`) and names the missing ones.
The avatar and JetPack Heroes (`package::EXTRAS`) are optional (until 1.8.1 they were required, and players
without JetPack Heroes couldn't start): VERIFIED 2026-10-31, built without both the Didj starts to "Select your
Country"; the app names the missing ones (a setting turns that off), and a bios.didj card lists them. `bios.didj` (Ribbit's idea,
not LeapFrog's): a zip of the `.lfp` files, read as if they lay loose in its folder; per product the newest version
wins, a loose file over the same one bundled (`package::packages_in`). VERIFIED: the NAND built from a bundle of the
13 packages is byte-identical to the one built from the loose files.

Cartridge dumps are 69206016 bytes: small-page NAND, 512 + 16 bytes per page, 32 pages per 16 KiB block, 4096
blocks. They hold UBI with one volume, "ubi_Cartridge", which contains FAT32.

### Cartridges (VERIFIED in Ribbit with Star Wars: The Clone Wars, unless marked)

- The cartridge is a second chip on the NAND controller: NFCONTROL bit 0 (NFBANK) selects it
  (`lf1000_select_cart`); the data, command and address ports are the internal chip's. Small-page commands:
  0x00 / 0x01 / 0x50 point at the first half, second half or spare area, then one column and three row
  bytes, and the page can be read at once (no 0x30). The ID read is 0x98 0x76 (Toshiba, 64 MiB).
- Detect: GPIO port A pin 18 low. Type: port B pins 2-5 (pin 5 high bit), which lightning-boot keeps in the
  Alive scratch register (bits 10-13; set/reset/read registers at 0xC0019010/14/18) for the kernel. 0x7 is
  production (OTP, ECC off), 0xF development. Ribbit answers 0x7 (VERIFIED: a real Didj logs "cart type read=7, used=7").
  The kernel prints "cart type read=7, used=7"; before Ribbit kept the scratch register it printed "read=0,
  used=7" (the shipped kernel then still took 7).
- The dump's spare areas carry software ECC (nand_oob_16, bytes 0-3 and 6-7), unused with ECC off.
- UBI attaches it as ubi2 (PEB 16 KiB, LEB 15360, VID header 0x200, data 0x400) and `rcS` ("Configuring
  Cartridge") mounts the FAT32 volume read-only at /Cart. The game is in /Cart/jdi (folder = ShortName), with
  meta.inf (Name, ProductID 0x000F0007, PreviewImage Description.png, Icon IconNormal.png) and App.so.
- From the menu (main wheel, cartridge item), Star Wars: The Clone Wars starts: title screen, then its attract
  demo (Kashyyyk-1.dmo), its files read from /Cart/jdi (VERIFIED 2026-10-29, didjboot with DIDJ_KEYS).
- The kernel probes the slot only at start-up; what the console does when a cartridge goes in or out while on
  is UNKNOWN (Ribbit puts it in before power-on).

## Display (VERIFIED in Ribbit unless marked)

The MLC (0xC000_4000, kernel drivers/lf1000/mlc) composes the 320 x 240 picture over a background colour
(white at the menu). Registers at the menu, 1.35.2.4222: SCREENSIZE 0x00EF013F (the size less one), CONTROLT
0x0C02 (enabled, video on top). Layer 0: A8R8G8B8 (format 0x0653) at 0x01200000, the kernel's frame buffer
(LF1000_MLC_FB_BASE, 18 MB): the start-up screens. Layer 1: R5G6B5 (0x4432) at 0x21500000, 4096-byte rows: the
3D engine's output (the menu). Layer 2 (video): YUV 4:2:0, Y 0x0124B000 (its block bit kept elsewhere: the driver
mentions MEMCONTROL), Cb 0x2124B800, Cr 0x212A3800, 4096-byte rows, scale across 0x800 (1:1) and down 0x5DB.

Addresses with bit 29 set are "block" (2D) addresses: segment (16 MB of SDRAM) in bits 24-28, row V in
12-23, byte U in 0-11 of a 4096 x 4096-byte square. Software maps them (through the MLC device's mmap) and
writes them directly (the splash video does). The memory controller stores the square in 2 KiB blocks of
64 x 32 bytes, 64 blocks to a row (POLLUX data book 22.2.4, Table 22-2 "display mode"): SDRAM offset =
segment << 24 | V[11:5] << 17 | U[11:6] << 11 | V[4:0] << 6 | U[5:0]. Texture mode (Table 22-3, how the 3D
engine reads textures and palettes) stores each block as 4 x 2-byte cells: ... | V[4:1] << 7 | U[5:2] << 3 |
V[0] << 2 | U[1:0]. Segment 1 (0x21xxxxxx) is SDRAM 16-32 MB, above the kernel's `mem=18M`
(`mlc::block_sdram`; VERIFIED: the menu's textures, written by the CPU at plain SDRAM addresses, appear).

## 3D engine (POLLUX data book Release 0.91, chapter 22, unless marked)

The data book is at gp2x.dev (the GP2X Wiz has the same chip). It documents the whole engine; Ribbit models it
in `crates/ribbit-didj/src/ga3d.rs`. What the menu (1.35.2.4222) uses is VERIFIED by it drawing correctly.

- Command processor: a queue in SDRAM (the menu's: 0x01300000-0x0131FFFC). 0x04 CMDQSTART, 0x08 CMDQEND (the
  last word), 0x0C CMDQFRONT (software's write pointer), 0x10 CMDQREAR (the engine's read pointer; GUESS:
  reset by writing CMDQSTART), 0x14 STATUS (idle flags 0xBF0000). Commands by bits 28-31: 15 = register fill
  (bits 16-24 count - 1, bits 0-10 register word index, bits 11-15 wait/interrupt flags), 4-13 = one-word
  head that is also the first data word, written to register CMDID * 2 (1, 1, 1, 1, 2, 2, 2, 2, 1, 1 words;
  9 also loads the palette), 14 = NOP. The library waits for idle with CONTROL 0x40000004 (NOP flag).
- CONTROL (0x20) starts a sub-module: 0 the primitive processor, 1 the GTE, 2 the TSE, 3 the rasterizer
  (mode bits 3-4: 1 memory fill, 2 LUT fill, 3 texture cache clear). The TSE's inverse culling flag is bit 9
  (VERIFIED 2026-11-07: the library draws each 2D quad as TSE 0x40000402 then 0x40000602; with bit 8 Clone
  Wars' menus and video showed half of each quad); bit 10 triangle (1) or rectangle mode.
- Primitive processor (PRIMCON1 0x100: bit 0 GTE, 1 matrix palette, 2 index buffer, 6-7 index size,
  8-15 valid streams): indices from IDXSTART to IDXEND (0x104, 0x108, inclusive), up to 8 vertex streams
  (0x120 + 12n: address, stride, param = destination word bits 20-31, count - 1 bits 8-19, type 0-7), a
  per-vertex control table (PPARAM 0x110-0x11C, end/loop at 0x10C). The menu: indexed triangle lists, 16-bit
  indices, stream 1 positions (s15.16 into C0), stream 4 texture coordinates (into C4).
- GTE: a 4-wide float vector processor; 512 instructions at 0x800, 252 input/constant vectors at 0x1000.
  Instruction bits: 27-31 ID, 26 output (vertex 24-25, 3 = the current one; component 22-23: position,
  colour A R G B, texture coordinates) or working register 22-25, sources at 17-21 and 12-16 (bit 4 =
  constant, paged by SETPAGE), output modifier 7-11, write mask 3-6, delay 0-2. SETPAGE (31): page 1 in bits
  8-11, page 0 in 0-3 (the data book's figure and example disagree; the menu's program only makes sense
  this way). The modifier table (22-22) is printed one row late: 0 = xyzw, 3 = wxyz, 24-27 = xxxx..wwww,
  28-31 = -x..-w. MAD (11) adds the last MUL result (GUESS). Pipeline timing isn't modelled.
- Clipper: 0 <= x, y, z <= w, then Xs = left + W * Xc / Wc, Ys = bottom - H * Yc / Wc (VPORTBOT, VPORTH,
  VPORTLEFT, VPORTW at 0xF0-0xFC, floats; the menu: 239.6, 240, -0.5, 320, so pixel centres are at whole
  coordinates).
- Rasterizer: render target and Z buffer are 16-bit sub-segments (11-bit ids: segment << 3 | n; n's
  2048 x 1024-byte area is at U (n & 1) * 2048, V (n >> 1) * 1024) through 2-bit-per-256-pixel address tables.
  The menu: render target sub-segment 0x0A, three buffers (rows 0, 256, 512), Z at rows 768, 0x319E clear.
  Textures: TEXSUBSEGMENT {segment, page[4:2]} + TEXINFO page[1:0]; a page is 1024 x 512 bytes, 32 to a
  segment in 2 x 2 groups. The menu uses R4G4B4A4 (mode 41) textures modulated by the vertex colour, alpha test
  GREATER 0, alpha blending (source alpha, 1 - source alpha) and Z LESS.
- Dithering: RENDERSTATE bit 11 (GRP3D_DITHERENB, data book ch. 22: R8G8B8 to R5G6B5), set per game. On real
  units Sonic, Foster's Home and Clone Wars show a pattern and Fists of Foam none (community reports). Ribbit
  honours the bit with the setting "3D dithering (original)" (off by default: colours rounded). The pattern
  itself isn't documented: GUESS, a 4x4 ordered (Bayer) one. Checked 2026-11-08 (didjboot `DIDJ_DITHER=1`, title
  screens): Sonic sets the bit, 40% of pixels change by one step of red, green or blue; Fists of Foam sets it
  too, but only green moves (one step of 6 bits; its art is 5 bits a colour, exact in red and blue), which
  would be hard to see and fits "no pattern".
- Not modelled yet: fog, mipmaps, tile-indexed textures, the Z-valid buffer, interrupts, timing.
  Memory fill's value: GUESS bits 0-15 (the data book says 8-15).

`didjboot` with `DIDJ_FRAMES=<folder>` saves the screen every 100 million instructions when it changed, and
`DIDJ_FRAME=<file>` the last one (PPM).

## Menu and starting a game (VERIFIED in Ribbit, firmware 1.35.2.4222, English)

- AppManager always opens the menu (libLightningBase: `CGamesManager::PushApp("BLT/BLT.so")`); the menu
  pushes the chosen game's App.so. No flag file or argument starts a game directly.
- First start: Select your Country, "Is this OK?", name keyboard, grade wheel, confirmations, then an intro
  video and the main wheel. Later starts: "Select a name" (profiles, then GUEST; the first highlighted),
  then the main wheel at "My Didj"; DOWN is "My Games" ("Select a Game": the cartridge first, then JetPack
  Heroes). A game's panel shows its meta.inf `LargeIcon` (else `PreviewImage`), a 256x128 texture drawn
  unscaled. Once a profile has played, an animated avatar sits in the panel's corner.
- The panel's art is `LargeIcon` only when it is 256x128; Hannah Montana, Indiana Jones, Nicktoons, SpongeBob
  and Wolverine name a 64x64 `IconSelected.png` there, and their panel shows `PreviewImage` (VERIFIED in Ribbit).
- The autostart's last press must end before it is dropped: kept held, the kernel auto-repeated KEY_A forever
  (`od -x /dev/input/event2` showed value 2 events and no release), so no game ever saw another A press.
- A cartridge whose `updates/` hold a newer package (Tinker Bell, Clone Wars, HSM, Wolverine: fwpatch 1.33.5)
  installs it at power-on and powers off ("Power down."); Ribbit powers it on again.
- Ribbit's library starts a chosen game (`ribbit_didj::autostart`): it recognises "Select a name", the
  wheel's "My Didj"/"My Games" labels and "Select a Game" from white-text masks (`menu_masks.bin`, made from
  Ribbit's own frames), and the game by its art; it presses A/DOWN only on a recognised, still screen and
  gives up after two minutes or when the player presses a button. A console not yet set up stays at setup.
  didjboot: `DIDJ_START=<art png>` or `DIDJ_START=cart`.

## Clock (VERIFIED in Ribbit 2026-10-31)

- Linux's tick is TIMER0 matching every 10 ms (4.59375 MHz = PLL1 147 MHz / 32, match 45930; HZ 100). Its
  handler always counts a tick (`do { timer_tick(); } while (intertick > TIMER_SYS_TICK)`), so a second
  interrupt for the same match counts twice. Until 1.8.1 Ribbit raised the timer's interrupt as long as its
  INTPEND was set; Linux clears the interrupt controller before INTPEND, so it took every tick twice and
  the Didj's clock ran at double speed (/proc/uptime 40 s in 20 s of Didj time). Games that move by measured
  time (players: Super Chicks) ran at double speed; sound and games that wait for the screen did not. The
  controller now latches the match (an edge). Frame rates are unchanged (menu 33 fps, Clone Wars and Super
  Chicks as before).

## Power off and unclean starts (VERIFIED in Ribbit; sources: hwmon-lf1000.c, monitord, launch_main, init.d/ubi)

- Power button: GPIO port C pin 20, high while pressed, rising-edge interrupt; hwmon-lf1000 reports
  KEY_POWER ("Power Button" input), monitord tells the app, AppManager shows its shutdown screen and
  calls Shutdown(); `/etc/init.d/shutdown` unmounts everything, then lf1000_poweroff sets VDDPWRONSET
  (bit 7) in ALIVEGPIORSTREG (0xC0019004). Fresh boot to power cut: ~2.3 G cycles; 3.0 s in the app.
- Unclean start: /flags/booted still there, so init.d/ubi runs `fsck.vfat -n` on each UBI volume. Any
  finding (even "Reclaimed 2 unused clusters") touches /flags/needs_repair and /Didj is not mounted;
  launch_main then finds no main app and shows DOWNLOAD_FAILED.png ("Download Failed / Please Try
  Again"), waiting for USB (LeapFrog Connect runs `usbctl -a fsck`). Ribbit used to stop the machine
  like pulling the batteries, which made this happen; it now presses power and waits for the cut.
- Closing (`Didj::shut_down`, frontend `power_off`): the USB cable pulled first if it is in, then the power
  button; 3D drawing skipped meanwhile; up to 40 s of the PC's time (was 15 s). Measured 2026-11-12 in
  didjboot: power pressed in Clone Wars gameplay to the cut is ~3.9 G cycles = 10 s of the console's time,
  in Original and Enhanced alike (at the menu ~3 s). On a PC running the Didj below ~67% of real time the old
  15 s ran out, and the NAND was saved mid-shutdown: an unclean start and, in Original mode, the tune-up
  screen at the next start. GUESS that this is the player's "tune-up screen after closing with [x]"
  (2026-11-01); the app log says "the Didj did not power off in N s" when it happens.
- Whenever the Didj turns itself off cleanly (a cartridge's update, the USB cable pulled after a LeapFrog
  Connect sync, a crash in Original mode), the app writes the save at once, before turning it on again, so
  what it holds survives even a forced end of Ribbit later. A forced end (Task Manager) otherwise loses the
  whole session since the last save: Ribbit saves the Didj only when the game closes.
- The app turns a Didj that turned itself off on again (a cartridge's update powers off once: VERIFIED
  2026-10-31 for Tinker Bell, Clone Wars, HSM and Wolverine, fresh console, both modes), but not after a
  third power-off in a row within a minute of starting: it leaves it off and says so. A player saw a loop
  (health and safety, shutting down, again), likely a game crashing in Original mode, where launch_main
  powers down after a crash.
- **/Didj's free cluster count (fixed 2026-12-02).** Ribbit's image builder (`fatfs::Writer::finish`)
  leaves the FSInfo free count unknown (0xFFFFFFFF), and Linux keeps it so while nothing asks for the free
  space. dosfsck 2.11 reports that ("Free cluster summary uninitialized"), so every file check found
  something: in Original mode every crash and every start after a power cut ended at the tune-up screen on a
  volume with nothing wrong (VERIFIED in didjboot with a save taken while running). `brio::set_free_count`
  counts it at each power-on; the same save then checks clean (exit_code=0) and starts.
- **Repair (app, 2026-12-02):** Emulation > Didj > Repair the Didj's storage…, also offered when the Didj
  reaches its tune-up screen (launch_main's "needs_repair fsck pending" or "*** NEEDS REPAIR ***" on the
  console) or keeps turning itself off. It builds the NAND again from the packages, with the player's files
  read from the save or none (factory), as LeapFrog Connect's repair formatted /Didj; the save before is kept
  as `.nandblocks.before-repair` (`didj::repair_storage`).
- Quitting Tinker Bell (its menu's Didj Home, "Are you sure you want to exit?" Yes) ends AppManager with 42,
  which launch_main restarts without a file check (VERIFIED 2026-12-02 in didjboot, Original+ at 1x, the owner's
  save): no tune-up screen. A player's tune-up after quitting it (1.10.1) wasn't reproduced.
- didjboot: DIDJ_KEYS=...:POWER, DIDJ_SAVE=<.nandblocks> (start from an app save), DIDJ_SAVE_OUT=<file>.
  A broken save is repaired by DIDJ_TYPE=$'fsck.vfat -a /dev/mtdblock9
rm -f /flags/needs_repair
poweroff'.

## Audio lag (measured 2026-11-12)

Two buffers sit between a game and the PC's speakers. The Didj's own: its kernel's audio driver
(drivers/lf1000/i2s/main.c) keeps 8 fragments of 4 KiB = 256 ms of sound, and Brio keeps them filled.
Measured in Clone Wars gameplay (didjboot, `Dma::pcm_queued` every million cycles): Original mode 216 ms on
average (0-256), Enhanced 117 ms. That is the firmware's behaviour, as on a real Didj (players report audio
lag on real ones too). Ribbit's: the audio output's jitter buffer, held at 100 ms (`audio_out` TARGET, every
console), and until 2026-11-12 PCM out kept a 4 KiB fragment only once all of it had played (up to 32 ms
more); now it keeps the samples as they go out (`Dma::sent`). Original mode's extra lag is the Didj's own;
GUESS: Original's slower processor (1x) keeps Brio's mixer further ahead of a game that is busy.

## Enhanced and Original modes (Ribbit; `ribbit_didj::enhanced`, Didj menu)

Enhanced (the default) fixes faults in the Didj's own software; Original runs it as LeapFrog shipped it.
Either applies from the next power-on (start or Reset; a loaded state keeps its NAND). didjboot:
`DIDJ_ORIGINAL=1`, `DIDJ_CPU_SCALE=n`. Research (2026-10-30): no public list of Didj firmware bugs exists (LeapFrog's support
pages only give "tune-up"/sync advice; the opendidj RELEASE-NOTES bugs are pre-release, fixed by 1.0.3).
Players' reports (via the user): crashes when launching a game or while playing, sometimes ending at the
tune-up screen; lag when files load, slow loading, a laggy menu, audio lag when buttons are mashed, slowdown
with many files; pulling a cartridge out turns the console off. Found by reading firmware 1.35.2.4222:

**The tune-up screen** ("Please Connect To Your Computer / Your Didj needs a tune up", ATTENTION_NEEDED.png)
is launch_main's PENDING_REPAIR_STATE; only plugging in USB leaves it. launch_main enters it when
/flags/needs_repair is set (kept in step with the USB driver's flag, `update_needs_repair`):

1. At power-on, after a power-off without a shutdown (/flags/booted still there): init.d/ubi's file check
   of /Didj found anything (or took over 30 s, or printed over 20 lines).
2. After AppManager (the menu, and the game running in it) exits abnormally (any code but 0, 3, 42; e.g.
   134 abort, 139 segmentation fault): `usbctl -a fsck` found anything. A crash leaves files half written.
3. With /Didj/doom present (a package install from a cartridge, pkupdate-cart, or a LeapFrog Connect
   transfer cut short) at power-on, or after a USB transfer: `usbctl -a fsck` found anything (else
   "Download Failed").

Every check is fsck_watch.sh -> fsck_vfat.sh -> `fsck.vfat -n` (dosfsck 2.11): look only. The repair step
is commented out ("skipping fsck delete option on errors"); the repair came from the PC side.

- **FIXED (Enhanced): checks repair first.** fsck_watch.sh runs `/sbin/fsck.vfat -a $DEVICE` (log
  /tmp/fsck_repair.log) before its timed check. Covers all three paths.
- **FIXED (Enhanced): a crash goes back to the menu.** Without a finding, launch_main turned the console
  off after a crash (only a game's 139 with /tmp/appso restarted), although its comment says "Restart
  AppManager instead of powering down". Enhanced restarts AppManager (removing /tmp/appso so the menu
  comes up), at most 3 times per power-on.
- **FIXED (both modes, Ribbit accuracy): the factory serial number.** A real console has
  /mfgdata/UnitID.txt; Ribbit's Manufacturing_Data was empty. Then init.d/mass_storage (`set -e`) died on
  `echo $BRD_REV > /Didj/brd.rev` whenever /Didj was not mounted (path 1), g_file_storage never loaded,
  launch_main dropped needs_repair and showed "Download Failed" instead of the tune-up screen.
  `Nand::add_factory_data` writes "00000E0300000001" (form from mass_storage's check; "03" the board ID,
  VERIFIED on real consoles; last 8 digits Ribbit's own) at power-on when the partition is empty. Saves
  made before 2026-11-07 keep "00000E0000000001" (board ID 0 then).
- How Enhanced writes them: each edited file (`EDITS`) as newer uncompressed JFFS2 nodes (4 KiB each,
  crates/ribbit-didj/src/jffs2.rs) in the first unused block after each root file system image
  (read-only mount, so the kernel never writes there).
- **VERIFIED in didjboot (2026-10-30):** an unclean save with 2 lost clusters: Original exit_code=1 then
  the tune-up screen; Enhanced "Reclaimed 2 unused clusters", the menu. A lost cluster written to
  /dev/mtdblock9, then `killall -ABRT AppManager`: Original "*** NEEDS REPAIR ***", tune-up screen;
  Enhanced "Reclaimed 1 unused cluster", the menu again. ABRT with a clean volume: Original powers down;
  Enhanced the menu again. A Ribbit power cut in the middle of an 80 MB write left the volume clean.
- **FIXED (Enhanced): more memory.** Linux got `mem=18M` (lightning-boot board.h, CONFIG_MACH_LF_LF1000;
  video and 3D memory at 18-32 MB, LF1000_MLC_FB_BASE 0x01200000 built into the kernel): ~16 MB for system
  and game, no swap, MemFree ~3.5 MB at the menu, a small file cache (files re-read with software ECC).
  Enhanced: 64 MB of SDRAM (`enhanced::SDRAM_SIZE`) and lightning-boot's four command lines start
  `mem=32M@32M mem=18M` (in place of `mem=18M init=/sbin/init`, the default init): 50 MB, as LeapFrog's 64 MB
  development board had (`mem=50M`, CONFIG_MACH_ME_LF1000, with the video memory moved, which this kernel
  can't). The high bank comes FIRST: in order, mem_init frees the page structures of the gap, pfn_valid()
  stays true for the video memory there, and AppManager's mapping of the screen oopsed (NULL pointer at
  0x62); out of order the kernel says "MEM: unordered memory banks. Not freeing memmap." and keeps them.
  VERIFIED: "Memory: 32MB 18MB = 50MB total", MemFree ~36 MB at the menu, the menu, Clone Wars' demo.
- **FIXED (Enhanced): a faster processor.** `Didj::set_cpu_scale`: the processor runs n times its clock
  (n x 393 MHz; Didj menu: original, 2x (default), 3x); timers, DMA sound and frames keep theirs (only
  `clocks().0` is scaled), so time stays right and games get more instructions per frame. Start-up to the
  menu: 12.7 s (1x) -> 11.2 s (2x) of Didj time. Host cost: the Clone Wars demo, 76 s of Didj time, 51.6 s
  CPU at 1x, 58.5 s at 2x (one P-core): mostly idle, so a faster clock lengthens idle more than work.
  Ribbit counts one cycle per instruction (a real ARM926 takes more: caches, memory), so its 1x already
  gives games about as much as a real console or more.
- **Ribbit speed (both modes):** waiting for an interrupt now skips to the next timer or DMA event, the
  next frame or the end of the run (was 64 cycles at a time: 290 million interpreted waits in the demo);
  the clocks and the GPIO detection are worked out again only after their registers (or the inputs)
  change; `ArmJit::step` runs cached blocks one after another within the slice (`chain`; lockstep test
  `lockstep_random_programs_chained`). Clone Wars demo, 30000 M cycles on one P-core: 71.4 s -> 50.5 s CPU.
  The rest is the compiled code itself (~6.5 instructions and ~38 ns a block; register caching and direct
  block links would be next): ~170 M instructions a second while the console is busy.
- **Gameplay speed (1.7.1):** in 3D gameplay GA3D took ~70% of the time, not the CPU (guest registers kept
  in host registers, write-through, measured no gain and were dropped). GA3D now: triangles are set up
  into a batch (`Tri`: vertices, edges, bounding box and a copy of registers 0..ZSCALE), drawn when the CPU
  write that started them ends, before a memory or LUT fill or a rectangle, and before a triangle whose
  texture lies in a 2 KB SDRAM tile the batch writes (render target and Z buffer marked per triangle). A
  pool of up to 4 threads (one fewer than the PC's) draws 8-row bands, each taking every triangle in order,
  so every pixel sees the same order: frames and pixel counts are bit-identical to drawing one by one on all
  15 cartridges. Also exact: inline round/floor (no SSE4.1 library calls), colour decoding by table,
  power-of-two texture wrap by mask, the transparency key only when used, no x/y or unused texture
  coordinates interpolated, allocation-free clipping, GTE inputs loaded whole. Clone Wars demo at 1x on
  P-cores 90% -> 182%, Didji Racing 96% -> 152%. Frame skipping (`Bus::skip_frames`, a setting, off by
  default): decided at layer-address flips, at most 2 in a row; the GTE still runs, so the game runs the
  same (same instruction count and PC after 24000 M cycles); 4 E-cores: Didji Racing 71% -> 115%. Start-up
  (1.8.0): a TLB invalidate by MVA (c8 c5/c6/c7 1) emptied the whole TLB and the JIT's fast tables
  (~170 KB each time); Linux's flush_tlb_range issues one per page, 50739 in the first 2000 M cycles. Now only
  that page goes (`Cp15::invalidated`, `ArmJit::flush_pages`; whole flush for sections and the FCSE): 5754
  flushes, same instruction count and PC. MCR p15 c7 (cache maintenance, 10.8 M at start-up) no longer ends a
  compiled block (exact mode still matches the interpreter). Boot seconds 2-5: 40/94/69/114% -> 88/135/88/128%,
  the wait for the menu 370-890% -> 750-1600%, the menu 110-250% -> 330-550% (unpinned i9). Left in the slow
  seconds: Linux's software ECC (`nand_calculate_ecc`, ~15% of second 2) and nand_read_buf's byte-at-a-time
  data port reads (~7%). Since then both run natively (`linux_nand`: found in the kernel by their code, the
  same bytes and registers and the same instruction count; the JIT never runs or links into them,
  `ArmJit::stops`). VERIFIED with didjboot DIDJ_NAND_CHECK=1 DIDJ_JIT=0 (the kernel's code runs and is
  compared on return): 87633 calls in the first 2500 M cycles, 0 differed; exact mode still matches the
  interpreter. The timers no longer divide every 64-cycle slice (rate cached, ticks by subtraction; same
  results). Pinned to one P-core, boot seconds 1-5: 316/86/133/89/127% -> ~450/96/195/94/136%
  (DIDJ_NO_NATIVE=1 for the kernel's own code). A 4x larger recent-block table measured slower (flushes). `didjboot` DIDJ_SPEED=1 prints the speed for every second of Didj time,
  DIDJ_SKIP=<millions> skips frames from then.
- **Drawing time (GUESS, 1.8.0):** GA3D used to finish every command queue at once (STATUS always idle),
  so games paced only by their 10 ms timer ran at 50-60 fps; a real Didj shows ~30 in menus and ~20 in Clone
  Wars gameplay. Ribbit still draws at once but holds CMDQREAR back and STATUS busy until the time is up:
  22 cycles per pixel drawn (min of half the triangle's area and its clipped box), 64 per triangle, 1 per
  filled pixel, at 147.456 MHz (all GUESSES, no fill rate in the data book). Calibrated on a 120 fps film of
  "Select a name" (30 fps; Ribbit 33) and a YouTube recording of Clone Wars (~20 fps while scrolling; Ribbit
  18-20). Host speed rises (Clone Wars demo 175% -> ~440%) since fewer frames are drawn. `didjboot`
  DIDJ_GA3D_PIXEL=<n> sets the per-pixel cost.
- **Cartridges out or in while on:** AppManager exits 3, launch_main shows REINSERT_CART ("You will need to
  restart your Didj") and powers off on the next change; arch_reset is empty on the LF1000 ("XXX: this
  doesn't apply"), so the firmware can't restart itself, and the kernel probes the slot only at start-up.
  Ribbit already swaps cartridges cleanly: choosing another one presses power, waits for the power cut and
  starts again with it (and the game); no change made.
- **By design, not changed:** the "Get connected!" reminder (BLT.so, CScreenPlayerStats on the wheel,
  read 2026-12-02: at every 5th login since the last Connect when the profile has more than 15 Bitz, or
  for each 100 Bitz earned since then; B closes it; the autostart presses B); power-off when a cartridge goes in while on (LeapFrog: "correct
  functionality").
- **Saves from before the .nandimage fingerprint (before fc0be81)** mix two FAT layouts when applied to
  today's image: dosfsck 2.11 then runs for many minutes (more than 10 emulated) and fsck.fat 4.2 loops.
  The app sets such saves aside; don't test with them.

## Didjis and Connect's Base folders (VERIFIED 2026-10-31, players' files)

- Didjis are avatars (`Type="Avatar"`; the menu's CScreenSelectAvatar, "NO DIDJIS CREATED / Connect to your
  computer to create a character"). The Didjerator's packages are named with the console's unit ID,
  `DIDJ-0x000e000f-<UnitID>-<6 digits>` (product 0x000E000F, numbered per console), each a folder of that name
  (audio/*.ogg, <name>.json, PNGs at 24-240 px); meta.inf says `DeviceTypes="DIDJ"` (no `Device`),
  `ProfileAccess="0"`. Until 1.8.2 Ribbit read neither the name nor the meta.inf, so it left them out. Every
  avatar package is installed (`each_version_kept`), to /Didj/Data/Avatars/<folder>, where a player's
  LeapFrog Connect shows them (Mnt\<UnitID> \Data\Avatars beside Avatar1). VERIFIED: booted with two,
  `ls /Didj/Data/Avatars` lists Avatar1 and both. The menu leaves out an avatar whose meta.inf has no
  `Device="Didj"` line ("NO DIDJIS CREATED", though it logs "folder name while getting avatars is ..." for
  each); Connect's Didjis have only `DeviceTypes="DIDJ"`, so Ribbit adds the line to every avatar's meta.inf
  under Data/Avatars, from packages or carried over (`package::fix_avatar_meta`). `ProfileAccess="0"` (quoted)
  is taken as it is; changing it alone did nothing. VERIFIED (didjboot DIDJ_CARRY with Ribbit's own save,
  profile MOTIF in /Didj/Data/0): My Didjis > Select a Didji shows AstroGuy and both of the player's Didjis.
- Didjis Connect sends over USB (written by the PC onto the volume) are fixed at the next power-on
  (`carry::avatars_to_fix`). Since 2026-11-12 in place: `carry::fix_avatars_in_place` rewrites each such
  meta.inf on the volume and writes the changed LEBs anew as UBI does (`ubi::write_leb`: a free block, a
  higher sequence number, the old block erased); nothing else on the console changes. Before, the image was
  built again from the packages plus `carry::user_files`, which keeps only files at paths the packages don't
  have, so anything Connect changed at a package path was lost: GUESS that this is the player's "profile
  didn't persist after a sync" (2026-11-01); not reproduced with a real Connect.
  VERIFIED (didjusb `RIBBIT_USB_SYNC=power|unplug|app`: a meta.inf without `Device` and a profile file
  written by WRITE(10) as a PC does, then closed three ways): both files are in the save every way, the fix
  in place keeps the profile, and the next Original-mode start is clean (no file check) to the menu.
- LeapFrog Connect stops with an error unless the Didj's /Didj/Base holds `bootstrap-LF_LF1000` and
  `firmware-LF_LF1000` (a player: extracted into Connect's Mnt\<UnitID> \Base, it carries on). The
  Bootstrap and Device Firmware packages are now installed there too, beside being written raw; the Didj
  still starts to its menu.

## Saves across images (Ribbit, `carry`, VERIFIED 2026-10-31)

A save (`didj-<folder>.nandblocks`) holds the erase blocks that differ from the image built from the packages,
and `.nandimage` that image's fingerprint. Until 1.8.1 a save made on another image (new packages, Ribbit
building it differently as 1.8.1 did with micromods, a save from another PC) was set aside and the Didj
started fresh (players: "updating resets the Didj", "it doesn't accept my NAND image"). Now its files are
carried over: `carry::user_files` reads the Brio volume from the save's own blocks (the LEBs it holds, by
UBI sequence number; the new image's boot sector), keeps the files whose folder records, FAT entries and
clusters all lie in them (`fatfs::known_files`) and that the new image doesn't have, and the image is built
again with them added (`nand_with_files`). What the console writes there: /Data/<n>/ (profile.dsc,
profile.log, <game>/..., Backup/), /Data/GameIcons/, /Base/settings.cfg, /brd.rev. Its other changed blocks
(boot flags, factory data, Enhanced mode's fixes) are written again at each start. VERIFIED: Ribbit's own
save without its .nandimage, in the app: 14 files carried over, the Didj starts at "Select a name" with its
profile; a save set aside in 1.8.0 gives back its profiles. Emulation > Didj > Import a Didj save... makes
any save the Didj's (`didj::import_save`) and starts it. `examples/didjsave.rs` lists what a save holds.

## Library, installing games, real Didjs (Ribbit, `connect`, `didj_library`, 2026-11-12)

The Didj tab lists every game the console has. Built-in means an application `.lfp` in the firmware folder. Installed means read from the save's /Didj/ProgramFiles. Cartridge means a dump in the games folders. Not installed means an application `.lfp` anywhere else. A click starts the game from the menu in the chosen mode (`AutoStart` with the panel art read from the installed files).

- **Model.** The player's files are the files on the Brio volume that the image built from the packages doesn't have (`carry::files_beyond`; `carry::user_files` for a save made on another image). An installed game is just more of them, in `ProgramFiles/<folder>`. An install or uninstall builds the image again with the new list (`nand_with_files`) and writes the changed blocks as the save, the same path carry and Enhanced (new)'s `hle_to_nand` use. So installed games and saves are one save, `didj-<folder>.nandblocks`, read the same way by Original, Original+ (the NAND, with Enhanced's fixes outside Brio written again at each start) and Enhanced (new) (`files_beyond` into the HLE's file tree). VERIFIED by the ignored tests `didj::library_tests` (RIBBIT_DIDJ_DIR=didj): a profile and a game save written as Original, kept by Original+, changed in Enhanced (new), exported to a folder, the save deleted, imported, started in Original. Also: Foster's `.lfp` installed, listed with its art, present after a start in each mode (in Enhanced (new) in the file tree), uninstalled with its saves.
- **What Connect writes for a game** (VERIFIED as far as the menu goes: it lists ProgramFiles, `brio::install_folder`). The package's top folder goes to `ProgramFiles/`, every file as zipped. No registry was found: the menu reads each folder's meta.inf. The console makes `Data/GameIcons/<folder>.png` itself. A cartridge's volume holds the same package (`cart::files`). Whether Connect writes more (an install log, .md5 checks) is UNKNOWN.
- **A game's saves.** These are the folders its meta.inf `PersistentData` names (Foster's: `"/Data/0/MAC","/Data/1/MAC","/Data/2/MAC","/Data/GameWide/MAC"`). Without that key Ribbit uses `Data/<0-2>/<folder>` and `Data/GameWide/<folder>` (GUESS from JetPack Heroes' `Data/0/POW`). Uninstall keeps them unless asked. "Delete its saves" also removes the game icon.
- **Safety.** The save before each change is kept as `.nandblocks.before-library`. A Didj that boots from a real NAND dump isn't changed (nand_with_files ignores extra files there). A running Didj is turned off first, like a real one leaving its menu for Connect.
- **USB on a real Didj** (from the system's own scripts, VERIFIED in Ribbit's USB model above). With the cable in, `usbctl` offers the /Didj FAT volume as mass storage LUN 0. It stays "medium not present" until the PC sends LeapFrog's UNLOCK command (SCSI 0xC2), and LeapFrog Connect sends it. The device side could also be unlocked by a flags file (`/flags/usb_mass_storage` with UNLOCKED), but that means writing to the console's flags partition, so Ribbit doesn't suggest it. The safe, supported path is therefore Connect: it unlocks the drive, and the user copies files with Windows. Ribbit never talks to a real Didj.
- **Import from a real Didj:** a folder copied off its drive (Data/, ProgramFiles/, or a Didj/ folder holding them), or a folder holding its `didj.nand` (its Brio volume read with `ubi::read_volume`: GUESS that a real console's UBI reads the same; booting a real dump works, VERIFIED bd07abd). Only `Data/` and `ProgramFiles/` come in (`connect::transferable`), never `Base/` or `brd.rev`. Files the image has stay as built. Same paths are replaced. Didjis get `Device="Didj"` as at every build.
- **Export for a real Didj:** `<folder>/Didj/Data`, `<folder>/Didj/ProgramFiles` and a read-me with Connect copy steps. UNTESTED ON HARDWARE. Profile n replaces the real console's profile n. Export as a NAND image writes `didj.nand`: the 256 MB data area, mtd0..mtd7 end to end, with factory data. That is the format Ribbit boots and `Nand::from_dump` reads. It is for backups and other emulators, not for flashing (no safe way; UNTESTED ON HARDWARE).
**The player's files beside the save (`.files`, 2026-11-12).** `user_files` only gets back a file whose
folders' records lie in the save's blocks too. The kernel rewrites them as it writes (it updates the
folders' times), but a save Enhanced (new) wrote (the volume built afresh, the folders above a file as they
were) or one the PC wrote over USB (Windows leaves folder times alone) may hold none: VERIFIED 2026-11-12,
`user_files` gave nothing at all for a set-up console's Enhanced (new) save, so adding micromods (a new
image) would have started that Didj fresh. Every save now also writes `didj-<folder>.files`
(`carry::pack`: the player's files, `files_beyond`, with a CRC-32 of the save they go with); a save on
another image is carried from it when the CRC matches (`carry::unpack`), else from its blocks as before.
Micromods: adding their .lfp files to the firmware folder builds a new image at the next start, and the
player's files come over from `.files`.

## Didj save folders (Ribbit, `ribbit_didj::didj_import`, 2026-11-12)

A Didj save folder is a copy of the Didj's /Didj tree kept on a PC (from a backup or another emulator): the
folder itself, or a folder with it as `didj` or `assets/didj`; a pristine copy of Data may be beside it as
`assets/factory/Data`, installed games' packages in `assets/lfp`. Save states kept beside it can't be read.
The player's files there: `Data/<0|1|2>/profile.dsc` (key=value: Name, Grade, Points,
NumLoginsSinceLastConnect, AvatarPath=/Didj/Data/Avatars/<folder>/, ColorArt, LastSBShown), profile.log,
game progress under `Data/<n>/`, Didjis in `Data/Avatars/<folder>/`, `Base/settings.cfg`
(CurrProfile=0x<n>, Locale=en-us), themes in `Base/BLT/ColorArt/<theme>`, games in `ProgramFiles/<folder>`.

Emulation > Didj > Import a Didj save folder... (`didj::import_didj_folder`) takes that folder.
`didj_import::read` keeps the files under Data/, Base/settings.cfg, Base/BLT/ColorArt/ and ProgramFiles/
that the image built from Ribbit's packages doesn't have as they are and the factory copy doesn't have
either (a stock file of another firmware stays out); a game this Didj lacks is installed from its .lfp when
the folder has it (copied into an "Imported" folder beside the packages), else copied as files.
`didj_import::merge` puts them over the player's files the save had: a profile slot the import has replaces
Ribbit's whole slot. Without a settings.cfg on either side (a save of Data/ alone, on a Didj never set up) it
writes "CurrProfile=0x<n>
Locale=en-us
" (29 bytes, as in Ribbit's own saves), so the Didj starts at Sign
In. The image is then built with them (`nand_with_files`, which fixes Didjis' meta.inf), and the save
written with its `.files`; the save before is kept as `.nandblocks.before-folder-import` (with its
.nandimage). Enhanced (new) reads the same save (`files_beyond`).
VERIFIED 2026-11-12: unit test `didj_import::tests::reads_the_players_files` (a synthetic folder); ignored
tests `didj::tests::didj_folder_import` (Ribbit's /Didj written out as a save folder, a set-up console's
profile renamed IMPORTED, a Didji without Device: profile, Didji and game progress on the console in all
three modes) and `didj::tests::didj_folder_real_save` (RIBBIT_DIDJ_IMPORT_SAVE: a real save folder, Data/
only, profile 0 with a Didji: on the console in all three modes, and still there after closing).

## Serial console (Ribbit, VERIFIED 2026-10-31)

UART0 is Linux's console (`console=ttyS0,115200`): its log and BusyBox's root shell. The app keeps what
the Didj sends (`serial.rs`: escape sequences dropped, backspaces applied, 256 KB kept) for its window
(Emulation > Didj > Serial console), and types into `uart_rx` what the window or a terminal sends. With
"Offer to terminals" a TCP server on 127.0.0.1:2323 (`serial::PORT`; one terminal at a time, a new one
takes over) passes bytes both ways; telnet's commands are taken out (it is told the Didj echoes and sends
characters as typed: IAC WILL ECHO, WILL SUPPRESS-GO-AHEAD) and its Enter (CR LF, CR NUL) becomes CR.
VERIFIED: the ignored test `serial::tests::didj_shell_over_tcp` (RIBBIT_DIDJ_DIR=<packages>) boots a Didj, a
TCP terminal types `uname -r` and gets `2.6.20.1-leapfrog`, about 4 s after power-on.

## USB (VERIFIED in Ribbit 2026-10-31, firmware 1.35.2.4222; sources: lf1000_udc.c, file_storage.c, init.d/mass_storage, usbctl)

- The LF1000's USB device controller is at 0xC0018000 (to 0xC0018880), interrupt 20: 16-bit registers, one
  FIFO port per endpoint (0x30 + 2 * n), every byte moved by the CPU, no DMA. Indexed registers (EPSTAT, EPCTL,
  BRCR, BWCR, MPR) act on the endpoint in EPINDEX; status bits clear by writing 1. The cable is seen by the chip
  itself (SYSSTAT VBUSON/VBUSOFF, TEST bit 15), not a GPIO. Model: `ribbit_didj::udc`; the bus reset, the
  speed handshake (high speed) and SET_ADDRESS are the chip's part and done there. Its timings are GUESSES.
- At boot /etc/init.d/mass_storage loads g_file_storage (`luns=1 stall=0 removable=1 locked=1`), which enables
  the controller and its VBUS interrupts. With the cable in, monitord sees the "LF1000 USB" switch, the menu
  quits ("mUsbShutdownOccurred") and usbctl offers /Didj (UBI volume, FAT) as LUN 0.
- Device: vendor 0x0F63 (LeapFrog), product 0x0800, release 3.18, USB 2.0 high speed, one interface 08/06/50
  (mass storage, SCSI, Bulk-Only), bulk IN 0x81 and OUT 0x02, 512-byte packets. INQUIRY: "LeapFrog" "Didj" "0318".
  Windows (usbip-win2) lists it as "LeapFrog Enterprises : Didj" and installs "LeapFrog Didj USB Device".
- The disk is locked: TEST UNIT READY says medium not present (sense 02/3A) until the PC sends LeapFrog's
  vendor command UNLOCK (CDB 0xC2, 10 bytes, no data; LOCK is 0xC1). Then: unit attention 06/28, ready;
  READ CAPACITY 0x6C08F + 1 blocks of 512 (221 MB); block 0 is a FAT boot sector ("mkdosfs").
  Other vendor commands (file_storage.c do_vendor_command) read the battery, the clock, needs_repair.
- Pulling the cable: monitord sees "vbus is low", the system shuts down and powers off (the app turns it on).
  VERIFIED 2026-11-12 (didjusb): 10.5 s of the console's time from the pull to the power cut. Pressing power
  with the cable in also shuts down (8.2 s; /Didj is the PC's then, `umount: cannot umount /Didj`), and what
  the PC wrote was kept both ways.
- Closing the app with the cable in pulls it first (`Didj::shut_down`), and the PC's client is disconnected.
- On the bus only while its USB driver is loaded (`Udc::ready`: g_file_storage enabled the VBUS interrupt).
  A `usbip attach` while the Didj is starting waits for it (up to 30 s, `Server::set_ready`): Windows
  enumerates at once, and before, the descriptor requests went unanswered ("USB device not recognized",
  a player, 2026-11-01). When the Didj turns off or starts again while attached, Ribbit closes the client's
  connection (`Server::disconnect`): to Windows the cable is pulled; attach again once it is up.
- In the app: Emulation > Didj > Plug into this PC (USB): the shared USB/IP server (port 3240) offers the
  Didj; the cable is in while a client has it imported. Not tried with LeapFrog Connect yet.
- examples/didjusb.rs plays the PC's part (enumerate, unlock, read block 0); RIBBIT_USBIP=<seconds> serves
  the console over USB/IP instead.

## Plan

1. **M1 (done):** these notes, the package reader, and the NAND image.
2. **M2 (done):** boot lightning-boot and the kernel to its UART log (ARM926EJ-S from `ribbit-arm`, SDRAM, NAND
   controller, UART, timers, interrupt controller). Since then: user space, the Brio partition, DMA,
   AppManager and the menu running (splash sounds play).
3. **M3:** interrupts, timers, GPIO and the NAND controller, enough for the kernel to mount its file systems.
4. **M4:** display (MLC/DPC). The MLC's RGB and video layers draw (2026-10-29); DPC timing not modelled.
5. **M5:** audio and buttons.
6. **M6:** 3D engine. The command processor, primitive processor, GTE, clipper, TSE and rasterizer draw the
   menu (2026-10-29).
7. **M7:** frontend, saves, and an Enhanced/Original mode toggle (done 2026-10-30, see above).
8. **M8:** speed (ARM JIT).

## Save states (Ribbit)

A state is a version number, the machine (bincode, deflated: CPU with CP15 and TLB, SDRAM, devices, register
values) and the internal NAND's blocks that differ from the image built from the packages; the cartridge is left
out. The JIT starts empty after a load. `didjboot` with DIDJ_STATE_CHECK=<millions> saves there, runs 200
million instructions, loads and runs them again: CPU and SDRAM come out identical, with the JIT and in exact mode
(VERIFIED 2026-10-29 at the menu: 10 MB state, about 0.1 s to save and 0.2 s to load).
VERIFIED 2026-11-12 in the app's own path (STATE_VERSION 2; ignored test `didj::tests::didj_states_and_close`,
a set-up console at its menu): Original (8.9 MB), Enhanced (9.6 MB) and Enhanced (new) (4.0 MB) states load
and run on (167 flips in 5 s, picture shown), twice over; the close then takes 1.4-1.6 s and the next
Original-mode start finds no file check to do. Not yet tried in a game (RIBBIT_DIDJ_CART does that).
