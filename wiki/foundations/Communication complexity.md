---
type: foundation
summary: "How many bits two parties must exchange to compute a function of their inputs, a source of lower bounds for attention."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> A two-party communication protocol lets two players who each hold one part of an input exchange bits so that one output is computed; the communication complexity of a function is the smallest worst-case number of bits such a protocol sends. Every transcript of a deterministic protocol covers a monochromatic rectangle of the input matrix, so covering the matrix by monochromatic rectangles and finding large fooling sets give lower bounds, and set disjointness on two $N$-bit strings needs at least $N$ deterministic bits and $\Omega(N)$ randomized bits.

**Communication complexity** measures the information two parties must exchange when neither holds the whole input. It is the model behind the lower bounds on transformers that the wiki uses: when the positions of a sequence are split between two parties and the key-value cache is frozen, a $T$-loop transformer is simulated by a $T$-round two-party protocol carrying $O(Jdp)$ bits per round, so a lower bound on the bits a function requires bounds the loop count ([[xie2026expressivity]], Lemma 1). This page follows Roughgarden's course notes ([[roughgarden2015communication]]), which define deterministic and randomized two-party protocols, prove the rectangle and fooling-set bounds, and state the randomized lower bound for set disjointness due to Kalyanasundaram and Schnitger (1992) and Razborov (1992).

> [!note]
> This page writes the bit-string length as $N$, as [[Boolean circuit]] does, because $n$ is the wiki's number of training examples. Roughgarden's notes write it as `n`, and the quotes keep that letter.

## Definition

The basic object is a protocol between two players, Alice and Bob, who hold inputs from finite sets and exchange bits, with the speaker at each step fixed by the protocol as a function of the messages sent so far.

![[Two-party communication protocol]]

The cost of a protocol is its worst-case number of bits over all inputs, and the deterministic communication complexity of a function is the minimum cost of a protocol that computes it.

![[Communication complexity (definition)]]

Randomness is modeled as public coins shared by the two players, and the complexity counts bits in the worst case over inputs and coin flips.

![[Randomized communication complexity]]

The lower bounds in the next section come from the geometry of the function's input matrix. A rectangle is a product of a set of Alice's inputs and a set of Bob's inputs.

![[Monochromatic rectangle]]

The central lower-bound tool is a set of input pairs whose two-way crossings force different monochromatic rectangles.

![[Fooling set]]

The running example is set disjointness, the function that asks whether two bit strings have no coordinate where both are $1$.

![[Set disjointness]]

## Facts used in this wiki

A deterministic protocol traces a binary tree; the inputs that reach one leaf form a rectangle, and when the protocol computes a function that rectangle is monochromatic. This is the bridge from protocols to rectangles ([[roughgarden2015communication]], Lemmas 4.1 and 4.2).

![[Every transcript of a deterministic protocol is a monochromatic rectangle]]

Counting the leaves of the protocol tree then turns a lower bound on the number of monochromatic rectangles needed to cover the input matrix into a lower bound on the number of bits ([[roughgarden2015communication]], Corollary 4.4).

![[Deterministic communication complexity is at least the logarithm of the rectangle cover number]]

A fooling set is a way to supply many required rectangles: no monochromatic rectangle can contain two of its pairs, so a fooling set of size $r$ forces a lower bound of $\log_2 r$ bits ([[roughgarden2015communication]], Corollary 4.7).

![[A fooling set gives a lower bound on deterministic communication complexity]]

For set disjointness, the pairs $(u, \mathbf{1}-u)$ form a fooling set of size $2^{N}$, which gives a linear deterministic lower bound ([[roughgarden2015communication]], Corollary 4.8).

![[The deterministic communication complexity of set disjointness is at least N]]

Randomized protocols cannot escape the linear cost: set disjointness has randomized communication complexity $\Omega(N)$ for every constant error probability in $(0, \tfrac{1}{2})$ ([[roughgarden2015communication]], Theorem 4.11).

![[Set disjointness has linear randomized communication complexity]]

## Where it is used

- [[Expressivity of transformers]] and [[Looped transformers]] record the lower bounds that a frozen key-value cache forces on looped transformers. [[xie2026expressivity]] proves that, in the finite-precision tiled-softmax model, for any token partition with the query token in the first part and each initial embedding depending only on its owner's input, every $T$-loop frozen-KV looped transformer is simulated by an Alice-first $T$-round two-party protocol carrying $O(Jdp)$ bits per round ([[A frozen-KV looped transformer is a two-party communication protocol]]), that this round bound forces at least $k$ loops on $k$-hop layered pointer chasing in the size regime of its Theorem 4 ([[A frozen-KV looped transformer needs k loops for k-hop pointer chasing]]), and that the bandwidth bound together with the $\Omega(N)$-bit randomized lower bound for set disjointness forces $T=\Omega(N/(Jdp))$ loops, while a standard looped transformer computes it in two loops at precision `p` $=O(\log N)$ ([[Set disjointness needs linearly many loops when the key-value cache is frozen]]). The matching construction computes pointer chasing in $\lceil\log_2(k+1)\rceil$ standard loops at precision `p` $=O(\log(kM))$ ([[A frozen-KV transformer computes pointer chasing in logarithmically many loops]]).
- [[Depth and precision in attention]] uses the same communication viewpoint in its account of what is known about depth, comparing the frozen-KV round and bandwidth bounds of [[xie2026expressivity]] with cache-restricted counting bounds on a related pointer-chasing task.

> [!notation]
> - $T$ — the number of loops of a frozen-KV looped transformer, as in [[A frozen-KV looped transformer is a two-party communication protocol]].
> - $J$ — the number of heads of its layer; the source writes it `H`.
> - $M$ — the domain size of layered pointer chasing, as in [[A frozen-KV transformer computes pointer chasing in logarithmically many loops]]; the source writes it `m`.
