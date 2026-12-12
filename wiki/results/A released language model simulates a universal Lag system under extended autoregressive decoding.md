---
type: result
summary: "Gemini-1.5-pro-001 with extended autoregressive greedy decoding, one system prompt and a sliding window of length 2 simulates a universal Lag system with 2027 production rules on any input."
rigor: proved
kind: theorem
provenance: published
source: "[[schuurmans2024autoregressive]]"
locator: "Theorem 13"
assumes: ["[[Intermediate decoding steps]]"]
shows: ["[[Turing-machine simulation]]"]
architectures: ["[[Transformers]]"]
about: ["[[Turing completeness of transformers]]"]
review: draft
---

A Lag system is a classical model of computation, a rewrite system over strings; the paper shows that autoregressive decoding of a language model, generalized so that emitted tokens are appended to the sequence as the context window advances, realizes a restricted Lag system (Proposition 1). Any Turing machine is simulated by a restricted `(2,2)`-Lag system with context length 2 (Theorem 7), and applying the paper's algorithm to a specific universal Turing machine `U_{15,2}` gives a universal Lag system with 2027 production rules over 262 symbols (Theorem 11). The restriction matters: a restricted `(N,1)`-Lag system, which emits one symbol per step and so can never change the length of its memory string, is not Turing universal (Corollary 9) — which is why the decoding has to be the extended one. Theorem 13: for any string, gemini-1.5-pro-001 with extended autoregressive greedy decoding, the system prompt `S_{gemini}` and a sliding window of length 2 is able to simulate the execution of that Lag system on the string. The proof enumerates the 2027 cases: each rule's input is given to the model and its response verified to be the rule's output. From this, and the Church-Turing thesis that every computation is expressible by a Turing machine, the paper concludes that the released model under this decoding procedure is a general purpose computer.

```quote
Finally, Section 8 develops a single system-prompt that is able to drive a particular large language model, gemini-1.5-pro-001, to correctly apply each of the $2027$ rules under greedy decoding. This outcome allows us to conclude that gemini-1.5-pro-001 with extended autoregressive (greedy) decoding can exactly simulate the execution of $U_{15,2}$ on any input, hence it is a general purpose computer.
```

## Proof

Theorem 13 of [[schuurmans2024autoregressive]], proved in its Section 8 by enumeration: for each of the 2027 production rules `x_1 x_2 -> y` of the Lag system, the prompt `S_gemini x_1 x_2` is given to the model and the response is verified to correspond to `y`. The universality of the Lag system itself is Theorem 11 of the same paper, which reduces it to the universality of the machine `U_{15,2}`; Theorem 7's simulation of any Turing machine is by a restricted `(2,2)`-Lag system, whose rules emit one or two output symbols, and Corollary 9 shows the one-symbol case is not Turing universal at all. The quote above is the paper's own statement of this conclusion, from the overview of Section 1; the formal statement is Theorem 13 of Section 8.

## Remarks

- The decoding procedure is a generalization of autoregressive decoding: emitted tokens extend the sequence and the window advances, which standard bounded-window serving does not do; the paper introduces it in Section 2 because a bounded context cannot read arbitrarily long inputs.
- The demonstration is one model, one system prompt, greedy decoding with fixed seeds. The paper says it expects the same of almost all released models but has not verified it on others (Section 10).
- The verification covers the 2027 rule applications, not an end-to-end long computation; the step from "applies every rule" to "computes any computable function" goes through the Church-Turing thesis, which the paper states explicitly as its basis.
- The paper's closing conjecture — that a randomly initialized language model is already a universal computer and next-token prediction only makes its behavior understandable — is labeled a conjecture and is not proved.
- The result is about what the released model computes under the stated procedure; it says nothing about training.
