---
type: result
summary: "A decoder-only projected pre-norm transformer with strict causal saturated attention simulates one step of a Turing machine per decoding step, so every language decidable in time t(n) is recognized in t(n) steps."
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2024expressive]]"
locator: "Theorem 2, with Corollary 2.1"
assumes: ["[[Intermediate decoding steps]]"]
independent-of: [data, target, initialization, objective, algorithm]
shows: ["[[Turing-machine simulation]]"]
architectures: ["[[Transformers]]"]
about: ["[[Turing completeness of transformers]]", "[[Chain-of-thought expressivity]]"]
review: draft
---

Let $M$ be a Turing machine that on inputs of length $1+n$ runs for at most $t(n)$ steps, at most polynomial. There is a decoder-only projected pre-norm transformer with strict causal saturated attention, with or without positional encodings, that on input `$x` takes $t(n)$ decoding steps and then, with $|M(x)|$ additional steps, outputs $M(x)$ (Theorem 2): one decoding step simulates one machine step, so every language decidable in time $t(n)$ is recognized within $t(n)$ steps, `\mathsf{TIME}(t(n)) \subseteq \mathsf{CoT}(t(n))` (Corollary 2.1). The construction stores "diffs" of the tape — the state entered, the tokens written and the directions moved after each step — as the intermediate tokens, and reconstructs the value at the head position with a layer-norm hash. The values carry $O(\log(n+t(n)))$ bits, the paper's log-precision convention: enough precision to represent indices and sums across positions.

> [!notation]
> - $M$ — the Turing machine the transformer simulates.

```quote
Let $M$ be a Turing machine that, on input length $1+n$, runs for at most $t(n)$ steps (at most polynomial). There is a decoder-only projected pre-norm transformer with strict causal saturated attention (with or without positional encodings) that, on input $\$x$, takes $t(n)$ decoding steps and then, with $\left\lvert M(x)\right\rvert$ additional steps, outputs $M(x)$.
```

## Proof

Theorem 2 of [[merrill2024expressive]], proved in its Section 3.3. The diff sequence of the machine's run is written as the intermediate tokens; the layer-norm hash of the prefix sums of the diffs reconstructs, at any later step, the tape contents at the head position, so the next machine step is computed by one forward pass; the output is written in $|M(x)|$ further steps.

## Remarks

- The construction assumes strict causal masking (position $i$ reads tokens up to $i-1$ but not $i$), projected pre-norm and saturated attention; the upper-bound side of the paper's classification holds without them, but this lower-bound construction needs them.
- The precision is logarithmic, `O(log(n + t(n)))` bits: this is the log-precision setting, not constant bit size. A construction at constant precision is [[A constant bit-size transformer simulates any Turing machine]].
- With polynomial $t(n)$, Theorem 2's lower bound and Theorem 4's upper bound together give exactly `\mathsf{P}` for the transformers the lower bound is stated for — projected pre-norm with strict causal saturated attention; the upper bound alone holds without those assumptions. The paper states the equivalence twice, in its overview ("With a polynomial number of decoding steps, we show that transformers with strict causal attention and projected pre-norm are equivalent to the class `\mathsf{P}`") and in its summary of the results ("transformer decoders with a polynomial number of steps recognize exactly the class `\mathsf{P}`"), and records the lower bound's assumptions where it states Equation 1: "Our lower bound [...] assumes strict causal saturated attention and projected pre-norm, while upper bounds hold both with and without these architectural assumptions."
- The result says nothing about learnability: the paper states that its results say nothing about whether the constructions are findable by training (Section 5).
- The setting of the theorem is language recognition over formal languages, not generated text.
