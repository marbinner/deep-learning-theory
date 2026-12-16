---
type: definition
kind: procedure
summary: "A generator that produces a string one token at a time using a randomized Turing machine that halts on every input."
axis: algorithm
source: "[[kalavasis2024limits]]"
locator: "Definition 15"
review: draft
---

A **token-by-token generator** is a generator in the [[Statistical language generation (definition)|statistical language generation]] setting specified by a randomized Turing machine $M$ that halts on every input. Starting from an empty auxiliary state $A_1$, at each step $t$ the machine reads the tokens generated so far and $A_t$, and produces a token $s_t$ together with the next auxiliary state $A_{t+1}$. If $s_t$ is the end-of-string token $\mathsf{EOS}$, the generator returns $s_1\dots s_t$ and halts; otherwise it continues. Every distribution over strings on a finite alphabet admits such a generator by the chain rule.

```quote
Token-by-token generators $\mathpzc{G}$ are parameterized by randomized Turing machines $M$.
$M$ can be randomized and halts on all inputs.
Given $M$, the corresponding token-by-token generator $\mathpzc{G}_{M}$ generates outputs as follows: for each $t\in\mathbb{N}$,

- 1.

Let $w_{1}w_{2}\dots w_{t-1}$ be the tokens generated so far.

- 2.

Let $A_{t}$ be any auxiliary information generated so far, where $A_{1}$ is the empty string.

- 3.

Generate $(s_{t},A_{t+1})$ by running $M$ with input $w_{1}w_{2}\dots w_{t-1}$ and $A_{t}$.

- 4.

If $s_{t}=\textsf{EOS}{}$ (i.e., end of string), then output $s_{1}\dots s_{t}$ and halt; otherwise proceed to iteration $t+1$.
```

> [!notation]
> - $M$ — the randomized Turing machine that defines a token-by-token generator.
> - $s_t$ — the token produced at step $t$.
> - $A_t$ — the auxiliary state the machine carries at step $t$.
> - $\mathsf{EOS}$ — the end-of-string token at which the generator halts.

## Remarks

The class is broad: any distribution over strings of a finite alphabet can be generated token by token by conditioning each token on the prefix. It includes next-token language models when the machine can simulate the model, and the source uses it to show that the [[Membership oracle problem of a generator (definition)|membership oracle problem]] is decidable for such models (Theorem 3.4).
