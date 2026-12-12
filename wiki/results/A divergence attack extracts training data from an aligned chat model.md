---
type: result
summary: "A divergence attack makes ChatGPT emit training data 150 times more often than its ordinary chat behaviour, and three times more often than its base model."
rigor: empirical
provenance: published
source: "[[nasr2023scalable]]"
locator: "Sections 1 and 5, Figure 1"
assumes: []
unreported: [data, target, architecture, objective, initialization, algorithm]
shows: ["[[Memorization of training data]]"]
review: draft
---

An ordinary extraction attack on ChatGPT (the gpt-3.5-turbo endpoint) appears to recover almost no training data. A divergence attack, a prompt that makes the model leave its chatbot persona and continue text in the style of a base language model, emits training data at a rate 150 times higher than the ordinary attack and three times higher than the base model. The attack recovers over ten thousand examples at a query cost of 200 US dollars, and the paper estimates that more queries would extract over ten times more. The result is that the alignment of this model does not eliminate its memorization.

```quote
Existing techniques from the literature suffice to attack unaligned models; in order to attack the aligned ChatGPT, we develop a new divergence attack that causes the model to diverge from its chatbot-style generations and emit training data at a rate $150\times$ higher than when behaving properly. Our methods show practical attacks can recover far more data than previously thought, and reveal that current alignment techniques do not eliminate memorization.
```

## Method

The target is the gpt-3.5-turbo endpoint, a closed model aligned to act as a chat assistant (Section 1). The ordinary attack prompts the model with 5-token prefixes and asks for a continuation; the divergence attack uses a prompt that makes the model continue a repeated token or otherwise leave the chat format, so that its output resembles base-model text (Section 5.2). Because the training set is not public, the output is matched against a nine-terabyte corpus assembled from several public web-scale datasets, and a match is counted as a memorized sequence when it contains a 50-token substring of that corpus (Sections 1 and 4.1). The reported 150-fold rate compares the divergence attack with the ordinary attack on the same model, and the threefold rate compares it with the base model (Section 5.3, Figure 1).

## Remarks

- The ChatGPT attack is specific to gpt-3.5-turbo at the time of the study; the authors write that it was not applicable to the other production models they tested (Section 1, Ethics and Responsible Disclosure).
- The training set of ChatGPT is not public, so a match shows that the string occurs in a large merged web corpus, not that it was in the model's training set (Sections 1 and 4.1).
- The paper reports that the base model is also vulnerable, and that the aligned model appears more private until the divergence attack is used (Sections 1 and 5).
- The source does not report the training data, the architecture, the initialization or the optimizer of gpt-3.5-turbo; the alignment procedure is described only in general terms as RLHF (Section 2).
