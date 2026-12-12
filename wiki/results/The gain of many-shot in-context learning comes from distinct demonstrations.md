---
type: result
summary: On low-resource machine translation, repeating 25 demonstrations up to 1000 shots performs no better than 25 shots, so the many-shot gain comes from new examples rather than longer context.
rigor: empirical
provenance: published
source: "[[agarwal2024manyshot]]"
locator: "Section 4.6 and Figure 16"
about: ["[[Many-shot in-context learning]]", "[[In-context learning]]"]
assumes: ["[[Tasks with input-output demonstrations]]", "[[Many-shot in-context learning (definition)]]", "[[Causal language modeling on natural text]]", "[[Initialization from a pretrained language model]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On low-resource machine translation, a prompt built by repeating the same 25 demonstrations several times, up to 1000 shots, performs nearly the same as the 25-shot prompt and significantly worse than a prompt of 1000 distinct demonstrations. The paper separates the two effects of a longer prompt, more information and a longer context, by holding the 25 examples fixed and repeating them in shuffled order. The result says that, on this task, the benefit of many-shot in-context learning comes mainly from adding new examples rather than from the longer context.

```quote
Including more examples has two effects: (1) increasing information when using distinct samples, (2) but another of increasing the context length. To separate these two effects, we ran an experiment on low-resource MT by repeating 25 examples several times to create many-shot prompts with up to 1000 examples (shuffled ordering) and added the results in Figure 17. The performance with repeated examples stays nearly the same and significantly lags behind many-shot performance with distinct examples. On this task, the benefit of many-shot ICL mainly stems from adding new information as opposed to increasing context length.
```

## Method

Empirical. [[agarwal2024manyshot]] take the low-resource machine translation setup of Section 2.1 and build prompts of up to 1000 shots in two ways: from distinct examples of the FLORES dev split, and by repeating the same 25 examples several times in shuffled order. The test performance is averaged over three seeds, and Figure 16 shows the mean with its standard deviation. The comparison holds the number of shots and the prompt format fixed and varies whether the shots are distinct.

## Remarks

- The result is an observation on one task and one model. The paper does not test whether repeated examples help on another task.
- The result is about where the gain comes from; it does not say that the longer context has no effect at all. It says that, on this task, the repeated-example prompts do not gain what the distinct-example prompts gain.
- The text of the source refers to Figure 17 for this experiment, while the plotted result is Figure 16; the quote keeps the source's words.
