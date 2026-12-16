---
type: result
summary: "A gated recurrent model whose state is a square matrix needs a number of bits that grows linearly in the length of the sequence to solve associative recall when its model dimension is at most the square root of that length."
rigor: proved
kind: corollary
provenance: published
source: "[[arora2023zoology]]"
locator: "Corollary H.24"
assumes: ["[[Multi-query associative recall task]]"]
independent-of: [data, initialization, objective, algorithm, regime]
models: ["[[Associative recall task]]"]
about: ["[[Memory for selective recall]]"]
review: draft
---

The RetNet model — a gated recurrence whose state is a square matrix that one scalar decay multiplies at each step, which the source reads as a special case of Mamba and of GateLoop — needs a number of bits that grows linearly in the length of the sequence to solve associative recall, when its model dimension $d$ is at most the square root of that length. The bound is proved for that recurrence, with its fixed scalar decay, and not for a decay read from the tokens, which is what separates Mamba and GateLoop from it. The bound is on the number of bits that the model has to carry from one end of the sequence to the other, and not on the number of its parameters.

```quote
#### Corollary H.24 .

The RetNet model requires $\Omega(N)$-bits to solve AR for $d\leq\sqrt{N}$.
```

## Proof

In the source, Section H.6. The recurrence is unrolled into a sum of outer products of keys and values, so that the memory of the model at the last position is a matrix product of the input with fixed weights; a protocol that sends that memory solves the index problem on a bit string of the same length with $O(d^2)$ bits of communication, which Theorem H.23 of Jayram, Kumar and Sivakumar rules out below a linear number of bits.

## Remarks

- The bound is on the bits of the state that the model has to communicate, and it is a lower bound for the architecture, not a measurement of a trained model. The source pairs it with an experiment on RetNet in which the model dimension has to grow as the number of key-value pairs per example grows (Appendix F.1, Experiment 2). The quote is the source's own, with its `N` for the length of the sequence.
- The condition is on the model dimension $d$ relative to the length: above the square root of the length the argument gives no bound, and the source's own constructions for gated convolutions show that a model whose memory grows with the sequence can solve the task with a dimension independent of it. In the source the condition reads that `d` is at most the square root of `N`, the length of the sequence.
- The source states the corollary for RetNet, whose state is a square matrix that one fixed scalar decay multiplies at each step, and reads RetNet as "a special case of the recently proposed Mamba and GateLoop architectures, which replace the gamma term in RetNet with yet another input-dependent matrix" (Appendix F, item 2). This note names that recurrence itself and not the family of gated linear recurrences of [[Gated linear attention]]: the proof carries the fixed scalar throughout, and the gate of that family is read from the tokens, which is exactly what the source sets apart from RetNet. The source does not prove the bound for every gated recurrence.
- The task the corollary is about is the associative recall problem that the source sets up in Section H.6, immediately before it: key-value pairs together with one query appended at the end, and the value paired with that query (Appendix H.6, "The Space Complexity of AR"). It is the one-query case of the [[Multi-query associative recall task]], in which every position of the stream is a query, and not that task; the reduction of the proof sends the memory of the model after the last pair, so that one query is asked. The source's own text elsewhere calls the same bound a bound for Mqar (Appendix F.1, Experiment 2), so the two readings are the source's to reconcile.
- The `models` line of this note names no page. The hub `Model systems` plans one called [[Associative recall task]], described as recalling the value paired with a key earlier in the sequence; this corollary is about the one-query case of the task this note assumes, and the planned page is not written, so naming it here would point the reader at a page that does not yet say what the task is. The setting this result is stated in is recorded through the task it assumes.
- This is the closest thing to a state-size bound in the sources on this question, and it is a bound for one architecture at one dimension relative to length, not a law relating the state of a trained model to an error rate.