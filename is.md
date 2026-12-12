# Instruction Selection Notes

## Naive most simple covering

### $2 = add $0, $1 (also for other binops)
score(1) := fresh
score(2) := fresh
```s
mov $0, score(0)
mov $1, score(1)
add score(0), score(1)
mov score(1), $2
```

### $2 = icmp lt $0, $1 (also for other comparisons)
score(0) := fresh
score(1) := fresh
```s
mov $0, score(0)
mov $1, score(1)
setlt score(0), score(1), $2
```

### br i1 $0, label $1, label $2
```s
jif $1, $0
jmp $2
```

### br label $0
```s
jmp $0
```

### $0 = alloca _
const eval
* only allowed in start block
* not allowed for ptr

### $1 = load slot($0)
```s
mov $0, $1
```

### store $0, slot($1)
```s
mov $0, $1
```

### call glob($0) ()
```s
enter
call $0
leave
```

### $1 = call glob($0) ()
callframe := fresh
```s
enter
call $0
receive callframe
leave
mov callframe(ret), $1
```

### call glob($0) ($1, $2)
callframe := fresh
```s
mov $1, callframe(0)
mov $2, callframe(1)
enter callframe
call $0
leave
```

### $3 = call glob($0) ($1, $2)
callframe := fresh
```s
mov $1, callframe(0)
mov $2, callframe(1)
enter callframe
call $0
receive callframe
leave
mov callframe(ret), $3
```

### ret $0
```s
mov $0, ret
ret
```

### $4 = phi [$0, label $1], [$2, label $3]
add on predecessor edges

$1:
```s
mov $0, $4
```

$3:
```s
mov $2, $4
```

## List of instructions

* `mov <src:vreg|mem|score|imm>, <dst:vreg|mem|score>`
* `add <src:score>, <dst:score>`
* `setlt <lhs:score>, <rhs:score>, <dst:vreg|mem|score>`
* `jif <dst:label>, <cnd:vreg|mem|score>`
* `jmp <dst:label>`
* `enter [csi:call_site_id]`
* `call <fun:label>`
* `receive <csi:call_site_id>`
* `leave`
* `ret`

## List of operand types
* `imm`: Immediate
* `vreg`: Virtual Register
* `score`: Scoreboard Register
* `mem`: One of
    + Alloca slot
    + Spill slot
    + Param slot
    + Call site id relative argument/return slot
* `label`: Block or function label
* `call_site_id`: Slot that contains a whole call frame