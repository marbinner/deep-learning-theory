---
type: foundation
summary: "The length of the shortest program that prints an object, and the universal prior built on it."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> The Kolmogorov complexity of a finite binary string is the length in bits of the shortest self-delimiting program that prints it on a fixed universal prefix machine. It is determined by the string up to an additive constant depending only on the machine, most strings have complexity close to their length, and it is not computable; its exponential gives a universal prior that dominates every lower semi-computable sub-probability mass function up to a constant factor.

**Kolmogorov complexity** measures the information in an individual finite object by the length of the shortest program that produces it: the object is simple when it has a short description and complex when every description is long ([[grunwald2004shannon]], Sections 1 and 2.2). The idea was introduced independently by Solomonoff, Kolmogorov and Chaitin, and the survey of [[grunwald2004shannon]] compares it with Shannon information theory: Shannon entropy measures the average code length of a random source, while Kolmogorov complexity is a property of each individual string and does not presuppose a probability distribution over strings ([[grunwald2004shannon]], Section 1).

This page defines the prefix variant of Kolmogorov complexity used in the survey of [[grunwald2004shannon]], and the universal prior built on it. It states the four facts the rest of the wiki uses: machine independence up to an additive constant, the counting bound that makes most strings incompressible, the domination property of the universal prior, and the noncomputability of the complexity.

## Definition

The definition of [[grunwald2004shannon]] (Definition 2.6) fixes a universal prefix machine and measures the shortest program that prints the string and halts.

![[Kolmogorov complexity (definition)]]

The survey of [[grunwald2004shannon]] writes the string as `x`, its complexity as `K(x)` and the length of a program as `l(z)`; this note writes them $s$, $C(s)$ and $\lvert z \rvert$, because $x$ is an input vector, $K$ is a kernel and $l$ is a layer index throughout the wiki. The survey also extends the definition to functions and probability mass functions by taking the shortest program that computes the function or mass function ([[grunwald2004shannon]], Section 2.2.3), which is the form used in the domination theorem below.

Besides the unconditional definition, the survey of [[grunwald2004shannon]] defines the conditional variant, in which a program is given a second finite string as side information that costs nothing to supply to the machine (Definition 3.2).

![[Conditional Kolmogorov complexity]]

The universal prior of [[grunwald2004shannon]] is the mass function obtained by exponentiating minus the complexity. The Kraft inequality applied to the prefix-free programs gives a total mass of at most one ([[grunwald2004shannon]], Section 2.2.4).

![[Universal prior]]

The source defines it as two to the minus the complexity and calls it the universal distribution; here it is written $\mathrm{u}(s)$ and called the universal prior, to keep it apart from the [[Universal distribution]] of minimum description length, which is a distribution over samples standing for a statistical model. Because the mass of a string falls as $2^{-C(s)}$, simple strings get exponentially more mass than complex ones; the source describes this as a rigorous form of Occam's razor ([[grunwald2004shannon]], Section 2.2.4).

## What the definitions give

A string of length $N$ is printed by a program that contains it, so its complexity is at most $N$ plus a constant; the counting bound below says that this is the typical value, and that a string can be compressed by more than a fixed number of bits only for a small fraction of strings. For example, among the $2^N$ strings of length $N$, at most $2^{-10}$ of them have complexity at most $N - 10$: fewer than one in a thousand. This is the sense in which most binary strings are incompressible, while the definition allows some strings to have complexity much smaller than their length ([[grunwald2004shannon]], Section 2.2.2).

## Facts used in this wiki

The first fact, stated by [[grunwald2004shannon]], makes the complexity a property of the string rather than of a chosen machine. Two universal prefix machines can simulate one another with a program of fixed length, so their complexities differ by at most a constant that depends only on the two machines ([[grunwald2004shannon]], Section 2.2.1).

![[Kolmogorov complexity is machine-independent up to an additive constant]]

The survey illustrates the invariance with compilers between LISP and Java: a compiler in each direction converts a program with an overhead that depends only on the compiler, and the two inequalities give a fixed additive bound ([[grunwald2004shannon]], Section 2.2.2). Because the additive constant does not depend on the string, statements about complexity are written with an additive $O(1)$ term or with the notation $\stackrel{+}{<}$ of the source.

The second fact is the counting argument behind incompressibility. The programs of length at most $k$ form a prefix code, so there are at most $2^k$ of them, and only a fraction at most $2^{k-N}$ of the strings of length $N$ can have complexity at most $k$ ([[grunwald2004shannon]], Section 2.2.2).

![[Most strings have Kolmogorov complexity close to their length]]

The third fact is the property that makes the universal prior universal: it assigns at least as much probability to every finite binary string as any other lower semi-computable sub-probability mass function, up to a factor fixed by the complexity of that function. The survey states the theorem and refers to the textbook of Li and Vitányi for its proof ([[grunwald2004shannon]], Section 2.2.4).

![[The universal prior dominates every lower semi-computable distribution]]

The source notes that the lower semi-computable sub-probability mass functions include every computable distribution, including distributions with computable parameters that have a name, and that the universal prior is itself lower semi-computable ([[grunwald2004shannon]], Section 2.2.4).

The fourth fact of [[grunwald2004shannon]] is a limit rather than a tool: the shortest program cannot in general be found by a computer (Section 2.2.4).

![[Kolmogorov complexity is not computable]]

The survey states that complexity is upper semi-computable but cannot in general be approximated in a practically useful way, and that resource-bounded forms of complexity lack some of the properties of the uncomputable notion ([[grunwald2004shannon]], Section 2.2.4).

## Limits

The notion is uncomputable, so it is a reference quantity rather than an algorithm; the survey notes that universal codes are a feasible middle ground between Kolmogorov complexity and Shannon information ([[grunwald2004shannon]], Appendix A). The survey also treats the prefix variant only, mentioning that a non-prefix version exists without developing it.

The survey is a draft with errors according to its arXiv record and refers the reader to the textbook of Li and Vitányi for the statements when in doubt; it states the domination theorem with a reference to that textbook rather than proving it in the paper ([[grunwald2004shannon]], Section 2.2.4).

## Where it is used

Each of the following pages uses the definitions or facts above, for which [[grunwald2004shannon]] is the source:
- [[Compression bounds]] and [[The test loss of a language model is bounded by its empirical loss and its compressed size]]: the finite-hypothesis bound of the language-model result has a prior of Solomonoff type built from the conditional prefix Kolmogorov complexity of the model given its architecture; the result's remarks say that the source replaces the prior term by a computable code length of the model.
- [[Interpolating minimum description length rule]]: the rule returns the predictor with the smallest description length among the programs that fit the training set exactly, where a predictor is a program in a fixed prefix-free Turing-complete language and its description length is the length of the program in bits.
- [[Algorithmic alignment]]: the page notes that the alignment value of a target with respect to a network's modules resembles the Kolmogorov complexity of the target, and that any alignment yielding a decent sample-complexity bound is good enough unless the tightest bound is wanted.
