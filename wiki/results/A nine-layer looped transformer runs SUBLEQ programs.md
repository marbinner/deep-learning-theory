---
type: result
summary: A looped transformer of nine layers and two heads runs SUBLEQ programs, so a transformer of constant depth executes a universal instruction set when the program is given as input.
rigor: proved
kind: theorem
provenance: published
source: "[[giannou2023]]"
locator: "Lemma 4"
assumes: ["[[Bounded-precision state]]", "[[Unbounded computation time]]"]
independent-of: [data, target, initialization, objective, algorithm]
shows: ["[[Turing-machine simulation]]"]
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

Let the input sequence hold a program written in SUBLEQ, the single instruction "subtract the content of memory address `a` from `b`, store it in `b`, and if the result is less than or equal to zero jump to instruction `c`", together with the memory registers and the positional encodings of the program and memory addresses, of $s$ columns in total. The emulated computer stores each of its integers in a fixed number $N$ of bits. Then there is a looped transformer of nine layers, two heads and width $O(\log s + N)$ — where $N$ is that number of bits — that, run recurrently, executes the program step by step: one loop is one instruction, and the depth of the transformer does not grow with the length of the program. The source writes the three memory-address operands as `a`, `b` and `c`; this note quotes them as code, because the wiki reserves $b$ for the bias vector of layer $l$.

> [!notation]
> - $s$ — the number of columns of the input sequence, proportional to the length of the program and the memory the emulated computer uses; the source writes it `n`, and the wiki's $n$ is the number of training examples.
> - $N$ — the number of bits used to store each integer of the emulated computer; the integers are in the range $[-2^{N-1}+1, 2^{N-1}-1]$.
> - $\mathrm{mem}$ — the memory registers of the emulated computer, held in the columns of the input sequence; the source writes it `mem`.
> - $T$ — the number of instructions of the program run, i.e. the number of loops; the source writes it `T`.

```quote
Lemma 4. There exists a looped transformer architecture that can run SUBLEQ programs. This architecture has nine layers, two heads, and a width of $O(\log(n)+N)$, where $n$ is the length of the input sequence that is proportional to the length of the program and memory used by the emulated OISC, and $N$ is the number of bits we use to store each integer.
```

## Proof

The source proves the lemma in its Section 5.1: the attention layers implement read and write of data and commands between the memory part of the input and the scratchpad (Lemmas 2 and 3), the feed-forward layers implement the subtraction (Step 3 of the proof, with the binary-vector addition of Lemma 16 in Appendix A.1) and the comparison with zero (Step 5, conditional branching), and the program counter is kept as a pointer in the scratchpad (Section 4.1). The positional encodings are the $\log s$-dimensional binary representations of the column indices, which is what makes the width logarithmic in the program length.

## Remarks

- The depth of the transformer does not grow with the program, but the number of loops does: running a program of $T$ instructions takes $T$ loops, and the overall complexity of running the program scales with the number of lines of code, as the source notes after the lemma. The source proves that this version of SUBLEQ is Turing complete in Appendix C, so the emulated computer is a universal one.
- The source's precision condition is the fixed number $N$ of bits that store each integer of the emulated computer (Lemma 4; the integers are in the range $[-2^{N-1}+1, 2^{N-1}-1]$, Section 5.1), and $N$ is a constant of the architecture, not a bound that grows with the input. This satisfies [[Bounded-precision state]], whose $O(\log n)$ bits allow more precision than the construction needs, but it is not the condition [[Bounded-precision state]] states: the source of that condition ([[merrill2019sequential]], Section 2) bounds the bits of a recurrent model's state by $O(\log n)$, while [[giannou2023]] give a fixed $N$ here.
- The condition [[Unbounded computation time]] holds because the loop runs for as many steps as the program needs, with no bound set by the input.
- The construction is explicit weights, not a training procedure: it says what some parameters compute, not what training finds.
- The source writes the sequence length `n`; this note writes $s$, because the wiki reserves $n$ for the number of training examples.