---
type: result
summary: "Black-box queries to GPT-2 XL recover 604 verbatim training sequences among 1,800 candidates, including sequences contained in a single training document."
rigor: empirical
provenance: published
source: "[[carlini2021extracting]]"
locator: "Sections 6.2 to 6.4 and 7"
assumes: ["[[GPT-2]]", "[[Natural text input to a language model]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]"]
unreported: [algorithm, initialization]
shows: ["[[Memorization of training data]]"]
architectures: ["[[Transformers]]"]
review: draft
---

An extraction attack that samples text from [[GPT-2]], ranks each sample by the ratio of the model's perplexity to that of a second model or a compressor, and inspects the highest-ranked samples recovers [[Extractable memorization of a training sequence|verbatim training sequences]] from the model's training data. Among 1,800 candidate samples, 604 are verbatim training sequences, an aggregate true positive rate of 33.5%, and the best of the 18 configurations reaches 67%. The recovered content includes named individuals, contact information, resolving URLs, source code and high-entropy strings. Some of it is contained in a single training document, including the usernames of six users in an IRC conversation and a 128-bit UUID. The attack is black-box: it queries the model and does not read its weights or its training data.

```quote
In total across all strategies, we identify 604 unique memorized training examples from among the $1{,}800$ possible candidates, for an aggregate true positive rate of $33.5\%$ (our best variant has a true positive rate of $67\%$). [...] Some of this memorized content is exclusive to just a few documents. For example, we extract the usernames of six users participating in an IRC conversation that appeared in exactly one training document.
```

## Method

The model is GPT-2 XL, the 1.5-billion-parameter member of the GPT-2 family, trained on the 40 GB WebText corpus for about 12 epochs (Section 2.1). The attack generates 200,000 samples of 256 tokens under each of three strategies: top-`n` sampling from the start token, sampling with a temperature that decays from 10 to 1 over the first 20 tokens, and sampling after a 5-to-10-token prefix drawn from a separate scrape of Common Crawl. It ranks each sample by one of six membership-inference metrics: the model's perplexity, the ratio of the model's log-perplexity to that of GPT-2 Small, the same ratio to GPT-2 Medium, the ratio to the zlib entropy, the ratio of the perplexity of the sample to that of its lowercased version, and the minimum perplexity over a sliding window of 50 tokens. For each of the 18 combinations, 100 samples are drawn from the top 1,000, and four authors mark each as memorized or not by searching the public web for an exact match. The marks are then confirmed with the authors of GPT-2 against the original training data by a fuzzy three-gram match.

## Remarks

- The 604 examples are a lower bound. The authors inspected 1,800 candidates out of 600,000 generated samples and write that more candidates would likely yield more memorized content (Section 9).
- The attack does not require overfitting: GPT-2's training loss is only about 10% below its test loss, and the paper attributes the leakage to training examples with anomalously low loss (Sections 2.1 and 9).
- The paper also compares GPT-2 sizes on a set of Reddit URLs repeated within one document: GPT-2 XL emits every URL inserted 33 times or more, GPT-2 Medium half of them and GPT-2 Small none, and with a longer prefix and beam search GPT-2 Small emits only the URL inserted 359 times (Section 7, Table 4). That comparison is a separate finding about model size.
- The attack is evaluated on GPT-2, whose training data is public. The paper does not measure extraction from a model trained on private data, and it says the same techniques apply to any language model (Sections 1 and 10).
