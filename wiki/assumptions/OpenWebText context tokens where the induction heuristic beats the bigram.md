---
type: assumption
summary: "The inputs are next-token prediction examples from OpenWebText whose context's last token is in a whitelist where a beta-level induction heuristic beats the bigram model by at least a threshold."
axis: data
source: "[[Chan et al. 2022]]"
locator: "Induction results post, Appendix: How we picked the subset of tokens"
review: draft
---

The experiments run on a subset of OpenWebText: validation sequences of length 300. An example, a context and its next token, is kept when the last token of the context is in a whitelist chosen as follows. For each token $A$ of the corpus, the bigram log loss and the log loss of a beta-level induction heuristic are averaged over the tokens that follow $A$, and $A$ is kept when the bigram loss exceeds the heuristic loss by at least a threshold. The heuristic upweights the probability of the next token by the number $m$ of prior occurrences of $A$ in the same sequence that are followed by that token, against the number $n$ of the remaining occurrences, adding $\beta m$ to the logit of the next token and $\beta n$ to the logit of its complement on top of the bigram statistics. The selection is per conditioning token, not per token pair: the post filters on whether the last token in the context is in the whitelist, and says nothing about the next token.

> [!notation]
> - $A$ — the conditioning token: the last token of the context of an example, the token the whitelist is chosen over.
> - $\beta$ — the weight the heuristic adds to the logit of the next token per prior occurrence of $A$ followed by that token, and subtracts per occurrence of $A$ not followed by it.

```quote
Choose beta and threshold. Then for all sequential pairs of tokens, AB, in the corpus we compute: [...] If the bigram loss is larger than the induction heuristic loss by at least some small threshold for a given A token, we include that token.

(We can also run the same experiments while evaluating the loss on *all* tokens; this decreases the loss recovered relative to evaluating on just this subset.)
```

## Remarks

- The assumption fixes the data only: it says nothing about the architecture or the training of the model, which the results that cite it describe separately.
- The subset selection depends on the choice of $\beta$ and of the threshold, which the post does not report; the assumption covers the selection rule, not its parameters.
- The post notes that evaluating on all tokens instead of the subset decreases the loss recovered, so the subset is a favourable choice for the hypothesis it tests.