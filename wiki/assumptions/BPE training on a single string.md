---
type: assumption
summary: "The data is one training string over a finite alphabet, and the tokenizer is built by merging symbols of that string according to a merge sequence; the quality of the tokenizer is the compression utility of the string it produces."
axis: data
source: "[[zouhar2023formal]]"
locator: "Sections 2.1-2.3"
review: draft
---

The data is a single training string $\bm{x}$ over a finite alphabet $\mathcal{C}$, and a tokenizer is built from it by a **merge sequence** $\bm{\mu} = \langle \mu_1, \dots, \mu_M \rangle$: a sequence of $M$ merges, each of which replaces every occurrence of a pair of symbols — characters of $\mathcal{C}$ or symbols produced by earlier merges — by one new symbol. The merge sequence is **valid** when every merge pairs symbols that already exist when it is applied. The **compression utility** of a merge sequence on the string is the number of characters the sequence removes from it,

$$\kappa_{\bm{x}}(\bm{\mu}) = |\bm{x}| - |\operatorname{Apply}_{\bm{\mu}}(\bm{x})| ,$$

and the BPE training problem is to find the valid merge sequence of length $M$ that maximizes it.

```quote
We define the compression utility of a valid merge sequence $\bm{\mu}$ applied to $\bm{x}$ as the following function: $$\kappa_{\bm{x}}(\bm{\mu})=|\bm{x}|-|{\textsc{Apply}}_{\bm{\mu}}(\bm{x})|$$ (2) Note that for any merge sequence $\bm{\mu}$, $\kappa_{\bm{x}}(\bm{\mu})\geq 0$ and we take $\kappa_{\bm{x}}(\langle\rangle)=0$.
```

> [!notation]
> - $\bm{x}$ — the training string over the alphabet; the source writes it bold.
> - $\mathcal{C}$ — the finite alphabet of the string; the source writes it `\Sigma`, which the wiki reserves for the covariance matrix.
> - $\mu$ — one merge of the sequence: a pair of symbols, replaced by one new symbol wherever the pair occurs.
> - $\bm{\mu}$ — a merge sequence: a sequence of merges, each replacing a pair of symbols by one new symbol.
> - $M$ — the length of the merge sequence: the number of merges BPE makes.
> - $\kappa_{\bm{x}}(\bm{\mu})$ — the compression utility of the merge sequence $\bm{\mu}$ on the string $\bm{x}$: the number of characters the merges remove.
> - $\operatorname{Apply}_{\bm{\mu}}(\bm{x})$ — the string that remains after every merge of $\bm{\mu}$ has been applied to $\bm{x}$, left to right; the source writes it `\textsc{Apply}`.

## Remarks

- The condition fixes the data as one string and the tokenizer as a merge sequence over it; it says nothing about a distribution over strings, which is what the Markov-source assumptions of [[rajaraman2024analysis]] fix.
- The source notes that the merges of the standard implementation of Sennrich et al. (2016) consist of the yields of earlier merges rather than the merges themselves, and that for valid merge sequences the two formalizations coincide (Section 2.2).
- The compression utility counts characters removed from the training string only; it is not a loss on fresh data, and the source's guarantee is stated in terms of it (Section 3.2).