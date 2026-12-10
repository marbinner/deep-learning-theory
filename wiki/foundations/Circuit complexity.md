---
type: foundation
summary: "The size and depth of Boolean circuits that compute a function, and the classes that bound what a transformer computes."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> A Boolean circuit computes a function on bitstrings by a directed acyclic graph of logic gates; its size is the number of gates and its depth the length of the longest path from an input to the output. Fixing these resources gives the classes $\mathsf{AC}^{0}$ and $\mathsf{TC}^{0}$, and the last of them contains the saturated transformers over the floats that the wiki studies, when their internal functions are size-preserving.

**Circuit complexity** measures a function by the circuit that computes it rather than by the time of a Turing machine. A circuit is a finite computation on inputs of one fixed length, built from gates that each apply one Boolean operation; its size counts the total work and its depth counts the number of sequential steps, so depth is the resource that stands for the runtime of an idealized parallel computer ([[merrill2022saturated]], Section 4). Fixing the depth to a constant gives the classes this page defines: $\mathsf{AC}^{0}$ for unbounded fan-in AND and OR gates, and $\mathsf{TC}^{0}$ when threshold gates are added as well.

The wiki uses these classes because a transformer's forward pass is a computation of bounded depth, and an upper bound on a circuit class is therefore an upper bound on what the transformer can compute. The bound that motivates the page is Merrill et al.'s ([[merrill2022saturated]]): a saturated transformer over the floats whose internal functions are size-preserving is simulated by a constant-depth threshold circuit, and so lies in $\mathsf{TC}^{0}$. The page states that result below and points to the pages that use it.

> [!note]
> This page writes the input length of a circuit as $N$, because $n$ is the wiki's number of training examples. The papers quoted write it as `n`, and their quotes keep that letter.

## Definition

A **Boolean circuit** is the model of computation this page is about: a directed acyclic graph whose leaves carry the bits of the input and their negations, whose other nodes are logic gates, and whose output node carries the result. Its **size** is the number of its gates, and a circuit with one output computes a function from $\{0,1\}^N$ to $\{0,1\}$. This follows Merrill et al.'s review ([[merrill2022saturated]], Section 4); the textbook counts every node rather than only the gates, and allows AND, OR and NOT gates ([Arora and Barak 2009](https://doi.org/10.1017/CBO9780511804090), Definition 6.1).

![[Boolean circuit]]

The second resource is depth. A circuit of small depth can be evaluated in few sequential steps, because every gate at one level can be evaluated at once; its size is the total number of gates that have to be evaluated.

![[Circuit depth]]

A single circuit computes on inputs of one length only. A language is decided by a family of circuits, one for each length, and the family is non-uniform: the circuit for length $N$ need not be produced by an algorithm from $N$.

![[Circuit family]]

Fixing the depth to a constant gives the two classes that the transformer bounds use. The first has unbounded fan-in AND and OR gates and no threshold gates.

![[AC0]]

The second adds threshold gates: a threshold gate outputs $1$ when at least $k$ of its inputs are $1$. $\mathsf{TC}^{0}$ properly contains parity, which $\mathsf{AC}^{0}$ does not ([[merrill2022saturated]], Section 4).

![[TC0]]

## Facts used in this wiki

The first fact is a separation. Parity, the function that is $1$ exactly when an odd number of the input bits are $1$, is not in $\mathsf{AC}^{0}$: no constant-depth family of polynomial size with unbounded fan-in AND and OR gates computes it. The source states it without proof, citing Furst, Saxe and Sipser (1981) ([[merrill2022saturated]], Section 4).

![[Parity is not in AC0]]

The separation is what makes the classes useful as bounds: a function outside $\mathsf{AC}^{0}$ cannot be computed by any constant-depth circuit family of that kind, whatever the family is, and the result says nothing about a particular trained model. Together with the fact that parity is in $\mathsf{TC}^{0}$, which Merrill et al. record ([[merrill2022saturated]], Section 4), it places the two classes apart.

The second fact is the one the wiki uses for transformers. A saturated transformer over the floats — one whose attention weights are all $0$ or the reciprocal of the number of positions they average over, and whose embedding, scoring and activation functions are size-preserving — is simulated by a constant-depth threshold circuit, so it recognizes only languages in $\mathsf{TC}^{0}$. Over the rationals the same architecture recognizes every formal language, which is why the datatype is part of the statement ([[merrill2022saturated]], Theorem 1).

![[Saturated transformers over the rationals are universal and over floats lie in TC0]]

The bound is an upper bound on what the architecture can compute when its internal functions are size-preserving. It does not say what training finds, and it is stated for saturated attention, not for the softmax attention of a trained transformer; the statement's own remarks say so.

## Where it is used

- [[Expressivity of transformers]] uses these classes for the limits side of its subject, and shows the saturated-transformer bound above beside the limitations of hard and soft attention.
- [[Chain-of-thought expressivity]] uses circuit size as the resource that intermediate decoding steps buy. Its result [[Chain of thought simulates circuits of its size]] states that a constant-depth decoder with a number of chain-of-thought steps proportional to the size of a circuit simulates that circuit, and that polynomially many steps give exactly the problems decidable by polynomial-size circuits.
- [[Hardness of learning neural networks]] uses a circuit in its smallest model: a parity is computable in linear time by a circuit, and a network of polynomial size represents it, which separates what the network can represent from what an algorithm can find.
- [[Circuits and mechanistic interpretability]] uses the word *circuit* for a different object: a subgraph of the computational graph of a trained network, selected to explain one behaviour. That is not a Boolean circuit, and the two pages are about different things.
