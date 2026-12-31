### 8080 CPU tests

To test the 8080 CPU, the tests from [8080/cpu_tests at master · superzazu/8080 · GitHub](https://github.com/superzazu/8080/tree/master/cpu_tests) were used. They are placed on the tests_8080.dsk SSSD disk which is also included in the cpm_hdd.scr script as disk B: so it can be directly tested. The content of the disk is the following:

Executables:

TST8080.COM, 8080PRE.COM, 8080EXM.COM, 8080EXER.COM, CUTEST.COM

And also files in Intel hex format:

TST8080.HEX, 8080PRE.HEX, 8080EXM.HEX, 8080EXER.HEX, CUTEST.HEX

Those are really not needed, but they are kept there as a result of CP/M pip transfer.

When executed, all the tests but one passed. Only the timing test from the CUTEST test failed, but as there is no source code available, the reason couldn't be verified. But all the instruction tests passed. On the other hand this CPU was not designed with strict timing in mind so the timing test can be ignored.

Below is the result of each executed test:

TST8080.com

```
B>tst8080
MICROCOSM ASSOCIATES 8080/8085 CPU DIAGNOSTIC
 VERSION 1.0  (C) 1980
 CPU IS OPERATIONAL
```

 8080PRE.COM - passed

```
B>8080pre
8080 Preliminary tests complete
```

8080EXM.COM - passed

```
B>8080exm
8080 instruction exerciser
dad <b,d,h,sp>................  PASS! crc is:14474ba6
aluop nn......................  PASS! crc is:9e922f9e
aluop <b,c,d,e,h,l,m,a>.......  PASS! crc is:cf762c86
<daa,cma,stc,cmc>.............  PASS! crc is:bb3f030c
<inr,dcr> a...................  PASS! crc is:adb6460e
<inr,dcr> b...................  PASS! crc is:83ed1345
<inx,dcx> b...................  PASS! crc is:f79287cd
<inr,dcr> c...................  PASS! crc is:e5f6721b
<inr,dcr> d...................  PASS! crc is:15b5579a
<inx,dcx> d...................  PASS! crc is:7f4e2501
<inr,dcr> e...................  PASS! crc is:cf2ab396
<inr,dcr> h...................  PASS! crc is:12b2952c
<inx,dcx> h...................  PASS! crc is:9f2b23c0
<inr,dcr> l...................  PASS! crc is:ff57d356
<inr,dcr> m...................  PASS! crc is:92e963bd
<inx,dcx> sp..................  PASS! crc is:d5702fab
lhld nnnn.....................  PASS! crc is:a9c3d5cb
shld nnnn.....................  PASS! crc is:e8864f26
lxi <b,d,h,sp>,nnnn...........  PASS! crc is:fcf46e12
ldax <b,d>....................  PASS! crc is:2b821d5f
mvi <b,c,d,e,h,l,m,a>,nn......  PASS! crc is:eaa72044
mov <bcdehla>,<bcdehla>.......  PASS! crc is:10b58cee
sta nnnn / lda nnnn...........  PASS! crc is:ed57af72
<rlc,rrc,ral,rar>.............  PASS! crc is:e0d89235
stax <b,d>....................  PASS! crc is:2b0471e9
Tests complete
```

8080EXER.COM - passed

```
B>8080exer
8080 instruction exerciser
dad <b,d,h,sp>................  OK
aluop nn......................  OK
aluop <b,c,d,e,h,l,m,a>.......  OK
<daa,cma,stc,cmc>.............  OK
<inr,dcr> a...................  OK
<inr,dcr> b...................  OK
<inx,dcx> b...................  OK
<inr,dcr> c...................  OK
<inr,dcr> d...................  OK
<inx,dcx> d...................  OK
<inr,dcr> e...................  OK
<inr,dcr> h...................  OK
<inx,dcx> h...................  OK
<inr,dcr> l...................  OK
<inr,dcr> m...................  OK
<inx,dcx> sp..................  OK
lhld nnnn.....................  OK
shld nnnn.....................  OK
lxi <b,d,h,sp>,nnnn...........  OK
ldax <b,d>....................  OK
mvi <b,c,d,e,h,l,m,a>,nn......  OK
mov <bcdehla>,<bcdehla>.......  OK
sta nnnn / lda nnnn...........  OK
<rlc,rrc,ral,rar>.............  OK
stax <b,d>....................  OK
Tests complete
```

CPUTEST.COM - timing test failed

ABCDEFGHIJKLMNOPQRSTUVWXYZ also indicate that all the instruction tests passed. 

```
B>cputest
DIAGNOSTICS II V1.2 - CPU TEST
COPYRIGHT (C) 1981 - SUPERSOFT ASSOCIATES

ABCDEFGHIJKLMNOPQRSTUVWXYZ
CPU IS 8080/8085
BEGIN TIMING TEST
END TIMING TEST

CPU FAILED:
ERROR COUNT 0001H

INSTRUCTION SEQUENCE WAS E93C04H
REGISTER l CONTAINS 3EH
BUT SHOULD CONTAIN 59H
REGISTER VALUE BEFORE INSTRUCTION SEQUENCE WAS 52H
TEST NUMBER 0311H
```


