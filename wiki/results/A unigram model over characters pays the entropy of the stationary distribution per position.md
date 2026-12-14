---
type: result
summary: "On any ergodic character source the optimal model achieves the entropy rate of the source, while every unigram model over characters is lower-bounded by the length times the entropy of the stationary distribution."
rigor: proved
kind: theorem
provenance: published
source: "[[rajaraman2024analysis]]"
locator: "Theorem 2.1"
assumes: ["[[Unigram model over tokens]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
about: ["[[Tokenization]]"]
review: draft
---

Consider any ergodic data source over characters with stationary distribution $\pi_{\mathrm{stat}}$ and transition kernel $P(\cdot \mid \cdot)$, and let the loss be the cross-entropy on a fresh sequence from the source, measured per character. The unconstrained optimal likelihood model achieves the entropy rate of the source,

$$\min_{Q} \mathcal{L}_{\mathrm{test}}(Q) = \mathrm{H}(P) ,$$

while the loss of any [[Unigram model over tokens|unigram model]] $Q \in \mathcal{Q}_{1\text{-gram}}$ over characters is lower-bounded by the length $T$ of the sequence times the entropy of the stationary distribution,

$$\mathcal{L}_{\mathrm{test}}(Q) \ge T\,\mathrm{H}(\pi_{\mathrm{stat}}) .$$

The ratio of the unigram lower bound to the entropy rate can be made arbitrarily large for the switching Markov chains as the switching probabilities approach $0$ or $1$: the source's Example 2.2 takes the chain on $\{0,1\}$ whose two switching probabilities are both equal to $1-\delta$, where the entropy rate tends to the binary entropy of $\delta$ while the stationary distribution stays uniform, so the ratio of $T\,\mathrm{H}(\pi_{\mathrm{stat}})$ to $\mathrm{H}(P)$ goes to infinity as $\delta \to 0$.

```quote
#### Theorem 2.1 .

Consider any ergodic data source with stationary distribution over characters $\pi$. The unconstrained optimal likelihood model achieves cross-entropy loss,

$\displaystyle\min_{Q}\mathcal{L}_{m}(Q)=H(P)$

(3)

In contrast, the cross-entropy loss under any unigram model $Q\in\mathcal{Q}_{1\text{-gram}}$ is lower bounded by,

$\displaystyle\mathcal{L}_{m}(Q)\geq mH(\pi)$

(4)

The ratio of $H(P)$ and $mH(\pi)$ can be made arbitrarily large for the switching Markov chains in Figure 1 as the switching probabilities $p$ and $q$ approach $0$ or $1$. See Example A.1 for more details.
```

> [!notation]
> - $P(\cdot \mid \cdot)$ — the transition kernel of the source: the probability of the next character given the current one.
> - $\pi_{\mathrm{stat}}$ — the stationary distribution of the source; the source writes it `\pi`, which the wiki reserves for the circle constant.
> - $\mathcal{L}_{\mathrm{test}}$ — the cross-entropy loss on a fresh sequence from the source; the source writes it `\mathcal{L}_{m}`, whose letters the wiki reserves.
> - $T$ — the length of the fresh test sequence the loss is measured on; the source writes it `m`, which the wiki reserves for the width.
> - $\mathrm{H}$ — the entropy of a distribution: $\mathrm{H}(P)$ the entropy rate of the source per character, and $\mathrm{H}(\pi_{\mathrm{stat}})$ the entropy of its stationary distribution.
> - $Q$ — a likelihood model: a joint distribution over sequences of characters.
> - $\delta$ — in Example 2.2, the two switching probabilities of the chain on $\{0,1\}$ are both equal to $1-\delta$.

## Proof

The source proves it in Section 2: the optimal model attains the entropy rate by definition of the cross-entropy, and the lower bound for a unigram model follows from the fact that a unigram model assigns the same probability to every sequence with the same token counts, so its expected loss is at least the entropy of the stationary distribution per position.

## Remarks

- The theorem is about unigram models over *characters*: the dictionary is the alphabet itself, so the tokenization it describes is the identity. The gap it measures is what tokenization has to close.
- It holds for every ergodic source; the unboundedness of the ratio is a property of the switching family, where the entropy rate goes to zero while the stationary distribution stays uniform.
- The source's Example 2.2 gives the switching process on $\{0,1\}$ with both switching probabilities equal to $1-\delta$: the entropy rate tends to the binary entropy of $\delta$ while the stationary distribution stays uniform, so the ratio of the unigram lower bound $T\,\mathrm{H}(\pi_{\mathrm{stat}})$ to the entropy rate $\mathrm{H}(P)$ goes to infinity as $\delta \to 0$.
- The bound counts the characters of the sequence: with a nontrivial tokenizer the loss is measured on the tokenized string, which is what the results of Section 4 of the source bound above.