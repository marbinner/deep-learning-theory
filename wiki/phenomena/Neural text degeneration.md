---
type: phenomenon
summary: "Decoding by maximizing the likelihood yields repetitive text, and sampling from a truncated high-probability nucleus gives text closer to human writing."
home: "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
architectures: ["[[Transformers]]"]
status: partial
review: draft
---

> [!claim]
> In likelihood-trained language models, decoding by maximizing probability yields repetitive and overly generic text, and sampling from the full predicted distribution yields incoherent text, while sampling from a truncated top-probability nucleus gives text closer to human writing.

**Neural text degeneration** is the degradation that [[holtzman2020curious]] observed in text generated from a language model trained to maximize likelihood: [[Maximization-based decoding|maximization-based decoding]] such as greedy search and beam search produces text that is bland, incoherent or stuck in repetitive loops, and [[Pure sampling from a language model|pure sampling]] from the full distribution produces incoherent text. The term names the observation rather than a proposed cause: [[holtzman2020curious]] compares decoding methods on GPT-2 Large and proposes [[Nucleus sampling|nucleus sampling]], while [[welleck2020neural]] measures repetition and token-distribution mismatch in a likelihood-trained Transformer and reports that a training-time penalty reduces the degeneration. The observation matters because a model trained to give high probability to text does not give its highest probability to human-like text.

## The phenomenon

[[holtzman2020curious]] compares maximization-based and stochastic decoding of GPT-2 Large on held-out WebText, generating 5,000 passages conditioned on the first 1 to 40 tokens of held-out documents, and reports likelihood, diversity, repetition and human evaluation for each method (Section 4.1 and Table 1). Maximizing likelihood degenerates:

![[Maximization-based decoding of a language model produces repetitive text]]

Sampling directly from the full predicted distribution fails in a different way ([[holtzman2020curious]], Section 1):

![[Pure sampling from a language model produces incoherent text through its unreliable tail]]

Sampling from a truncated high-probability nucleus largely avoids both issues in that comparison ([[holtzman2020curious]], Abstract and Figure 3):

![[Nucleus sampling brings generated text closer to human text than maximization or pure sampling]]

Repetition also appears under a different model and training setup with the likelihood objective unchanged ([[welleck2020neural]], Section 4):

![[A likelihood-trained transformer repeats n-grams far more than human text under greedy decoding]]

## The smallest model that shows it

The decoding definitions on this page act on a single next-token distribution over a vocabulary: [[Maximization-based decoding]] selects the most probable continuation, [[Pure sampling from a language model|pure sampling]] draws from the whole distribution, and [[Nucleus sampling]] draws from the smallest set of tokens whose probability mass reaches a chosen threshold and renormalizes over it.

![[Maximization-based decoding]]

![[Pure sampling from a language model]]

![[Nucleus sampling]]

For repetition, the smallest mechanism [[holtzman2020curious]] measures is the probability the model assigns to a phrase after it has already occurred:

![[Repeating a phrase increases the probability that a language model repeats it]]

[[holtzman2020curious]] reports this positive feedback loop for most phrases tested, across phrase lengths and for phrases sampled from human text or drawn at random (Figure 4).

## Explanations

[[holtzman2020curious]] attributes maximization degeneration to the mismatch between maximizing probability and human language: the highest-scoring longer texts are often generic, repetitive and awkward, natural language rarely remains in a high probability zone for multiple consecutive time steps, and the model tends to assign high probability to repeated phrases even though human text does not tend to fall into repetition loops (Sections 1 and 4.3). The paper conjectures that this mismatch is an intrinsic property of human language: following Grice's maxims, people avoid stating the obvious, so making every word as predictable as possible is disfavored (Section 4.3). The same paper attributes pure sampling's failure to the "unreliable tail" of tens of thousands of low-probability candidate tokens that are over-represented in the aggregate, which nucleus sampling truncates (Section 1).

[[welleck2020neural]] reports that the likelihood objective itself assigns too much probability to sequences containing repeats and frequent words, unlike the human training distribution, and that a training-time penalty reduces the degeneration without a decoding fix (Abstract and Sections 4–5). The paper's token-level intervention reduces repetition at similar perplexity:

![[Token-level unlikelihood training reduces repetition of a likelihood-trained transformer]]

[[welleck2020neural]] lists possible causes of neural text degeneration, including an architecture that prefers repeats, an intrinsic property of human language, and a training objective tied to a fixed corpus, and says the cause is currently unknown while presenting the likelihood objective as a primary factor (Section 1).

## How robust is it?

The quantitative comparison of decoding methods in [[holtzman2020curious]] is on one language model, GPT-2 Large with 762 million parameters, and on held-out WebText; the paper also reports that with beam width at least 64 both GPT-2 Large and GPT-2 XL prefer to stop generating immediately after the context (Figure 1). Its comparison covers greedy decoding, beam search, stochastic beam search, pure sampling, temperature sampling, top-k sampling and nucleus sampling (Table 1). [[welleck2020neural]] measures repetition in a 16-layer Transformer with 8 attention heads trained at the word level on WikiText-103, with greedy and beam search and with top-k and nucleus sampling, and reports repetition and token-distribution mismatch in greedy continuations (Sections 4 and 6).

Within the source's comparison, all stochastic methods face repetition issues when their tuning parameters are set too low, which tends to over-truncate, mimicking greedy search, while high top-k values needed to match human distributional statistics often have high variance in likelihood, hinting at qualitatively observable incoherency issues ([[holtzman2020curious]], Sections 1 and 5.3). The source concludes that only nucleus sampling satisfies all its distributional criteria for desirable generations over its reasonable parameter range (Section 5.3). The training-time result is likewise limited to the source's architecture and dataset; [[welleck2020neural]] reports token-level unlikelihood training on WikiText-103 and says the method is architecture agnostic but tests one Transformer (Sections 5 and 6).

## What is not understood

[[holtzman2020curious]] says why human-written text is not the most probable text is a conjecture, attributes it to Gricean communication, and says standard per-word learning objectives are unlikely to solve the problem by themselves (Section 4.3). [[welleck2020neural]] states that the cause of neural text degeneration is currently unknown and lists candidate causes including architecture, intrinsic properties of language and the training objective, while reporting that unlikelihood training reduces the degeneration (Section 1). The page does not state how the effect behaves in other architectures, datasets or model sizes beyond those reported.
