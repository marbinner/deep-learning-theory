---
type: result
summary: Given transformer-based function blocks implementing any set of functions, a looped transformer of nine plus the largest block depth runs FLEQ instructions, so the depth of the computer does not grow with the length of the program it runs.
rigor: proved
kind: theorem
provenance: published
source: "[[giannou2023]]"
locator: "Theorem 2"
assumes: ["[[Bounded-precision state]]", "[[Unbounded computation time]]"]
independent-of: [data, target, initialization, objective, algorithm]
shows: ["[[Turing-machine simulation]]"]
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

Let there be $M$ transformer-based function blocks, where the block with subscript `i` has `l_i` layers and `h_i` heads and implements a function $g_m$ of two array inputs and writes its output to a third array, as in Definition 1 of the source. Then there is a transformer $\mathcal{T}$ of nine layers plus the depth of the deepest function block, with as many heads as the blocks have in total, and dimensionality $O(MD + \log s)$ — where $D$ is the maximum size of an array operand and $s$ is the length of the program — that, run recurrently $T$ times, executes $T$ instructions of any program written in FLEQ. The source writes the instruction as `FLEQ(a,b,c,m,flag,p,d_h,d_w)` and its action as code, because the letters are the source's own symbols for addresses and flags. So one loop runs one instruction and the depth of the computer does not grow with the length of the program.

> [!notation]
> - $\mathcal{T}$ — the looped transformer that runs the program; the source writes it `\mathcal{T}`.
> - $M$ — the number of transformer-based function blocks the computer offers; the source writes it `M`.
> - $\ell_{\mathrm{i}}$ — the number of layers of the function block with index $i$; the source writes it `l_i`, and `l` is the index of a layer throughout this wiki.
> - $h_{\mathrm{i}}$ — the number of heads of the function block with index $i$; the source writes it `h_i`.
> - $D$ — the maximum size of an array operand, held in $D$ columns of the input; the source writes it `d`, and `d` is the input dimension throughout this wiki.
> - $s$ — the total length of the program; the source writes it `n`, and `n` is the number of training examples throughout this wiki.
> - $T$ — the number of instructions run, i.e. the number of loops; the source writes it `T`.
> - $g_m$ — the function the function block with subscript `m` implements; the source writes it `f_m`, and `f` is the function a model computes throughout this wiki.
> - $\mathrm{mem}$ — the memory registers of the emulated computer; the source writes it `mem`.
> - $N$ — the number of bits used to store each integer of the emulated computer, as in Lemma 4; the source writes it `N`.

```quote
Theorem 2. Given $M$ different transformer-based function blocks ${\mathcal{T}}_{1},\cdots,{\mathcal{T}}_{M}$, there exists a transformer ${\mathcal{T}}$ of the form (1) with number of layers $9+\max\{l_{1},\cdots,l_{M}\}$, a number of $\sum_{i=1}^{M}h_{i}$ heads , and dimensionality $O(Md+\log n)$ such that running it recurrently $T$ times can run $T$ instructions of any program where each instruction is $\texttt{FLEQ}(a,b,c,m,\text{flag},p,d_{h},d_{w})$, and executes the following: [...] $\texttt{mem}[c]=f_{m}(\texttt{mem}[a],\texttt{mem}[b])\quad;\quad\text{if }\texttt{mem}[\text{flag}]\leq 0\text{ goto instruction }p$
```

## Proof

The source proves the theorem in Appendix D. The construction extends the SUBLEQ computer of Lemma 4: the subtraction of the one-instruction set computer is replaced by the call of any of the $M$ function blocks, selected by the instruction's function index, and the conditional branch is kept. The execution cycle is fetch, copy to scratchpad, call the function block, copy the result back to memory (Section 5.2).

## Remarks

- The depth of nine layers plus the depth of the deepest function block depends on the function blocks the program uses, not on the length of the program: running a longer program takes more loops, not more layers. This is what the source calls the constant depth of the FLEQ computer, and it is what lets a program of arbitrary length run on a fixed-size transformer.
- The function blocks must be implementable by transformers of the given form; the source constructs them for matrix multiplication, square roots and sigmoid activations (Section 5.2), and for arbitrary loss derivatives the number of heads grows polynomially in the program length (Remark 4).
- The source's precision condition is the fixed number $N$ of bits that store each integer of the emulated computer, as in Lemma 4; $N$ is a constant of the architecture. This satisfies [[Bounded-precision state]], whose $O(\log n)$ bits allow more precision than the construction needs, but it is not the condition [[Bounded-precision state]] states ([[merrill2019sequential]], Section 2, bounds the bits of a recurrent model's state by $O(\log n)$).
- The source writes the program length `n`; this note writes $s$, because the wiki reserves $n$ for the number of training examples.
- The construction is explicit weights, not a training procedure: it says what some parameters compute, not what training finds.