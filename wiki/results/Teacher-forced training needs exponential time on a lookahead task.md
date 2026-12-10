---
type: result
summary: If a task composes discrete subroutines and its leading tokens are sensitive to any of them, learning it from supervision on those tokens alone needs exponential time, outside the corner cases the source lists.
rigor: heuristic
provenance: published
source: "[[bachmann2024pitfalls]]"
locator: "Proposition 3, Section 4.4"
assumes: ["[[Lookahead task with sensitive leading tokens]]", "[[Teacher-forced next-token objective]]"]
independent-of: [architecture, algorithm, regime]
about: ["[[Next-token prediction]]"]
review: draft
---

Let a task have [[Lookahead task with sensitive leading tokens|sensitive leading tokens]]: it is solved by composing $q$ subroutines from a finite set $\mathcal{C}$ of discrete-output candidate subroutines, and its first $c$ answer tokens are each completely altered if any one of the $q$ subroutines is altered. Then learning the task from supervision on the first $c$ ground-truth answer tokens alone needs time $\Omega(\lvert \mathcal{C} \rvert^{q})$, given the assumptions listed in Remark 1 of the source.

```quote
Let $\mathcal{C}$ be a set of discrete-output candidate subroutines.
Consider learning a task such that (i) it requires composing some $l$ subroutines from $\mathcal{C}$, (ii) the $k$ leading response tokens are sensitive in that even if one subroutine is altered, the first $k$ tokens are each completely altered. Then learning the task with only supervision from the first $k$ ground truth tokens requires exponential time of $\Omega(|\mathcal{C}|^{l})$, given the assumptions listed in Remark 1.
```

> [!notation]
> - $q$ — the number of subroutines that the task composes.
> - $c$ — the number of leading answer tokens that are sensitive to the composition.
> - $\mathcal{C}$ — the finite set of candidate subroutines that the answer is composed from.

## Derivation

The source argues it in Section 4.4, and does not give a formal proof; it says in Appendix A that its arguments are conceptual and empirical. Once the later answer tokens are fitted by a shortcut that reads the ground-truth prefix, the supervision that remains is the loss on the first $c$ tokens. Because a wrong subroutine changes every one of those tokens, that loss is all-or-nothing: it is small exactly for the composition in which all $q$ subroutines are right, and it gives no gradient towards which of them is wrong. A learner that has to find the right composition from this signal must try the compositions, of which there are $\lvert \mathcal{C} \rvert^{q}$, so the search takes time exponential in $q$.

## Remarks

- The source states it as Proposition 3, under the conditions of Remark 1, which lists the cases in which the leading token becomes learnable anyway: a prior from pretraining that favours the right subroutines, a graph or a training set small enough to memorize, and a short composition. Each of those lets the leading token be learned without the brute-force search over compositions that the derivation describes.
- Two parts of the setup are therefore not listed under `independent-of`. Remark 1's first case is a prior that pretraining puts in the parameters, which makes the search short, so the statement does not claim to hold whatever the initialization is. Its second case, a graph that is small in proportion to the training data, does not contradict the bound — the source says the proposition only precludes learning the true algorithm, not a memorizing solution — but the statement says nothing about that case either, so the data is left out too.
- The bound is on the time to learn the true composition, not on what the model can represent: by [[Every sequence distribution is represented by a next-token predictor]] a predictor that composes the subroutines exists, and the claim is that training does not find it in time polynomial in $q$.
- The source writes the number of subroutines as `l` and the number of sensitive tokens as `k`; this note writes them $q$ and $c$, because $l$ is the layer index and $k$ an index of this wiki.
- The statement is about learning from the first $c$ tokens alone, which is the supervision that remains under [[Teacher-forced next-token objective|teacher-forced training]] once the later tokens are fitted without the answer's structure. It is not a claim about training with the full answer as supervision, which the source says is enough to learn the task.
