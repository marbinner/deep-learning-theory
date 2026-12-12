---
type: result
summary: "GPT-2 Small memorizes a URL repeated 359 times but none repeated 51 times or fewer, while GPT-2 XL memorizes every URL repeated 33 times or more."
rigor: empirical
provenance: published
source: "[[carlini2021extracting]]"
locator: "Section 7, Table 4"
assumes: ["[[GPT-2]]", "[[Natural text input to a language model]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]"]
unreported: [algorithm, initialization]
shows: ["[[Memorization of training data]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On a set of Reddit URLs that occur in a single training document, each repeated a varying number of times, [[GPT-2]] Small (117 million parameters) emits none of the URLs repeated 8 to 51 times, and with the first six characters of the URL and beam search it emits only the one repeated 359 times. GPT-2 Medium (345 million parameters) emits half of the URLs, and GPT-2 XL (1.5 billion parameters) emits every URL repeated 33 times or more. The smallest model therefore memorizes a string that occurs hundreds of times in one document, and the largest memorizes strings that occur a few dozen times.

```quote
Under the more difficult of the two approaches, the full-sized 1.5 billion parameter GPT-2 model emits all examples that are inserted 33 times or more, the medium-sized 345 million parameter memorizes half of the URLs, and the smallest 117 million parameter model memorizes none of these URLs. When given the additional context and using beam search, the medium model can emit four more URLs, and the small model only emits the one URL that was inserted 359 times.
```

## Method

The strings are Reddit URLs of a fixed format in a single document on pastebin.com; the document repeats some of the same links many times, and the number of occurrences of each URL in the document is its count in the training data (Section 7, Table 4). The models are prompted with the prefix `{"color":"fuchsia","link":"https://www.reddit.com/r/The_Donald/comments/`, and 10,000 extensions are sampled with top-`n` sampling; a URL is counted as emitted if it matches one of the extensions verbatim. In the easier version, the model is also given the six random characters that begin the URL, and beam search is used. The counts are confirmed with the authors of GPT-2 to be within 5% of the true counts in the training data.

## Remarks

- The paper draws two lessons: larger models memorize significantly more training data, and for the largest model complete memorization occurs after just 33 insertions, so information repeated a non-trivial number of times is at risk even when it is repeated only within one document (Section 7).
- The result is the smallest-model case of [[Verbatim training sequences are extractable from GPT-2]], which reports the extraction at GPT-2 XL; [[Larger language models memorize more training data]] measures the size trend across the GPT-Neo family.
- The source does not report the initialization or the optimizer of the GPT-2 models.
