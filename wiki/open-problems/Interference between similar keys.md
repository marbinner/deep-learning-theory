---
type: open-problem
summary: "How does retrieval error grow with context length when distractors share a variable number of attributes with the requested item?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For a sequence of keys that share attributes with the requested key in a controlled way, is there a single quantity of the key distribution — a similarity index or an effective number of competitors — that decides the retrieval error at every context length, and how does the error grow with the context length when that quantity is held fixed?

> [!notation]
> - $s$ — the planted item's asymptotic score advantage, as in [[Gaussian distractor scores in supplied clusters]].
> - $N$ — the number of effective distractors, as in [[ghaffari2026context]].
> - $\rho$ — the correlation between the scores of two tokens of the same cluster, as in [[Gaussian distractor scores in supplied clusters]].
> - $F$ — the two-level free energy of the distractors, as in [[The retrieval threshold of attention to a planted item with clustered distractors]].
> - $\beta$ — the inverse temperature of the softmax, as in [[Gaussian distractor scores in supplied clusters]].
> - $\alpha_{1}$ — the exponential growth rate of the number of clusters, as in [[Gaussian distractor scores in supplied clusters]].
> - $\Phi$ — the standard normal cumulative distribution function, as in [[ghaffari2026context]].
> - $\gamma$ — the almost-sure upper bound on the decisive item's attention logit, as in [[ghaffari2026context]].
> - $\tau$ — the temperature of the attention softmax, as in [[ghaffari2026context]].
> - $q$ — the probability that a distractor differs from the target at a given coordinate, as in [[Independent binary distractors with an exact target key]].
> - $a_{0}$ — the base accuracy, as in [[ghaffari2026context]].

## The question

No paper states this question as one conjecture, so there is no conjecture to embed here. What the sources do give are thresholds in one family of models: under [[Gaussian distractor scores in supplied clusters|Gaussian distractor scores in supplied clusters]], the planted item is retrieved or missed according to whether its asymptotic score advantage $s$ sits above or below a threshold that the distribution of the distractor scores fixes ([[The retrieval threshold of attention to a planted item with clustered distractors]], [[Count correction cannot lower the retrieval threshold below the square root of twice the cluster growth rate]], [[Averaging the scores within a cluster lowers the retrieval threshold below the count-correction threshold]]), and in the Gaussian abstraction of long-context retrieval the accuracy tends to a chance floor unless the signal margin grows like $\sqrt{2\log N}$ in the number of effective distractors ([[Many effective distractors require a signal margin that grows like the square root of the log of their number]]). None of these is a growth law in the context length for a fixed similarity structure: the thresholds compare the planted signal with the whole distractor ensemble, and what is missing for a precise statement is a model in which the number of distractors that share attributes with the requested key, and the number of attributes each shares, can be varied independently of the context length, with the retrieval error predicted from those two numbers alone.

The question also has to say what is held fixed. Growing the context length by adding more distractors of the same similarity structure and growing it by adding distractors of a new structure are different experiments; the sources separate them only where they introduce one more operation on top of a fixed ensemble. A solution should also say what "sharing attributes" means in the model it studies: the published work models similarity as a correlation between scores or as a mismatch in binary coordinates, and neither is a general notion of shared attributes.

## What is known

The partial results are thresholds, each in one model and one intervention.

- Under [[Gaussian distractor scores in supplied clusters|Gaussian distractor scores in supplied clusters]] — exponentially many clusters, each with exponentially many tokens, two tokens of a cluster correlated at $\rho$ — ordinary softmax retrieves the planted item when $s>F(\beta)/\beta$ and misses it when $s<F(\beta)/\beta$, with $F$ the two-level free energy ([[The retrieval threshold of attention to a planted item with clustered distractors]]). Correlation lowers the expected distractor log-weight at fixed token count, unlike adding duplicates, which raises it ([[park2026multiplicity]], Theorem 2).
- Count correction — dividing each token's weight by the size of its supplied group — has a sharp threshold that no choice of the inverse temperature after observing the scores can lower: $\sqrt{2\alpha_{1}}$, the square root of twice the cluster growth rate, attained at one fixed inverse temperature ([[Count correction cannot lower the retrieval threshold below the square root of twice the cluster growth rate]]).
- Averaging the scores within each cluster before exponentiation suppresses the token-specific noise that count correction keeps, and its optimal threshold is the strictly smaller $\sqrt{2\rho\alpha_{1}}$; on the interval between the two thresholds averaging retrieves and count correction fails even with an adaptive temperature ([[Averaging the scores within a cluster lowers the retrieval threshold below the count-correction threshold]]). The separation survives when exponentially many singleton distractors hide the planted item among groups of equal size, so group size alone does not identify the target ([[park2026multiplicity]], Corollary 6).
- In the extreme-value abstraction of long-context retrieval, one decisive item against $N$ effective distractors with independent Gaussian logits, the expected accuracy is at most $a_{0}+(1-a_{0})[\Phi((\gamma+\tau\log\tfrac{1-\rho}{\rho})/\sigma)]^{N}$, and near-one accuracy requires a signal margin growing like $\sigma\sqrt{2\log N}+O(1)$ ([[Many effective distractors require a signal margin that grows like the square root of the log of their number]]). The source's own diagnostics reject Gaussianity of the attention logits at every context length tested and independence at $N=100$, so it treats the bound as a diagnostic baseline ([[ghaffari2026context]], Appendix D).

Research on this topic — two original notes that study the question this page plans, listed here and not embedded as published results:

- [[Independent binary distractors with an exact target key]] — the setting of the original work: binary keys, each distractor flipping each coordinate independently, with the expected number of exact copies tending to a constant.
- [[Exact matches and near matches have different effects on attention to a binary key]] — the original result: with order-one exact matches their number stays random, and the total relative weight of all imperfect matches can converge to a positive constant even when no exact match occurs, so near matches alone take most of the attention.

## What a solution would have to show

A solution would have to state, for a named model of key similarity, a growth law for the retrieval error as the context length grows, with the similarity structure of the distractors held fixed and named. Three things the sources leave out are what such a statement must settle:

1. **A variable number of shared attributes.** The published model holds the similarity structure fixed: one correlation $\rho$ per cluster ([[park2026multiplicity]]); the original binary-key note holds one mismatch probability $q$ per coordinate ([[Independent binary distractors with an exact target key]]). A statement about a variable number of shared attributes needs a model in which the number of attributes each distractor shares with the requested key can vary, and the threshold or growth law must be written in terms of that distribution, not of a single parameter.
2. **The context length as the growing quantity.** The thresholds compare the planted signal with the distractor ensemble at fixed structure; the extreme-value bound grows with the number of effective distractors but assumes independent Gaussian logits, which the source's own diagnostics reject as to Gaussianity at every length tested and as to independence at $N=100$. A growth law must say what happens at finite context length, where neither the Gaussian asymptotics nor the extreme-value limit apply.
3. **A single predictive quantity.** The published work shows that different operations on the same ensemble — count correction, averaging, ordinary softmax — have different thresholds (theorems), and its frozen-encoder experiment shows averaging losing relevant mass when a group mixes relevant and irrelevant keys. A statement that one quantity of the key distribution predicts the error at every length must either cover those operations or say which it covers.

## Approaches tried

- **Gaussian two-level model with exact thresholds** ([[park2026multiplicity]]). Supplied clusters with exponentially many correlated tokens; sharp retrieval thresholds by free-energy methods, with count correction and averaging compared part by part. It went as far as the sharp thresholds $\sqrt{2\alpha_{1}}$ and $\sqrt{2\rho\alpha_{1}}$ and the hidden-singleton separation, and stopped at the fixed structure: one correlation per cluster, groups supplied from outside, a singleton planted item, and the exponential growth of every quantity with the dimension.
- **Extreme-value abstraction of long-context retrieval** ([[ghaffari2026context]]). One decisive item against $N$ independent Gaussian distractor logits; a finite-sample accuracy bound and the $\sqrt{2\log N}$ margin requirement. It went as far as the finite-$N$ bound and the gate prediction that reducing the candidate set replaces $N$ by $K$, and stopped at the abstraction: the source's diagnostics reject its Gaussian assumption at every context length tested and its independence assumption at $N=100$ on real attention logits, and the bound is not calibrated to any model.
- **Frozen-encoder sentence experiment** ([[park2026multiplicity]], Section 8). Cosine scores of all-MiniLM-L6-v2 on BANKING77 with label-supplied groups: averaging attains mean relevant mass $0.440$ against $0.342$ for count correction with eight same-intent distractor keys, but collapses to $0.005$ when a relevant group mixes relevant and irrelevant keys, and a label-aware oracle reaches $0.511$. The source says this is an illustration of the two operations, not a test of the Gaussian asymptotic model, and it does not validate any grouping algorithm.
- **Original binary-key study** (the two notes above). A single attention row with independent binary distractors: the exact-match count stays Poisson, and imperfect matches alone can take most of the attention. It stopped at one head and one key distribution, leaving open what happens for keys learned from correlated tokens.