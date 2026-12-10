---
type: assumption
summary: "One dataset is seen through two arbitrary invertible transforms: one network is trained on the pairs (Z_A x_i, y_i) and the other on (Z_B x_i, y_i), with the same labels."
axis: data
source: "[[ziyin2025proof]]"
locator: "Equations 6 to 9"
review: draft
---

One dataset $\{(x_i, y_i)\}_i$ is seen through two arbitrary invertible transforms. The first network is trained on the pairs $(Z_{\mathrm{A}} x_i, y_i)$ and the second on $(Z_{\mathrm{B}} x_i, y_i)$, where $Z_{\mathrm{A}}$ and $Z_{\mathrm{B}}$ are arbitrary invertible matrices and the labels $y_i$ are the same for both. The two training sets are the two "views" of the same data; the source presents them as a mathematical abstraction of a multimodal dataset, one modality per view.

```quote
Now, we will train two networks (with potentially different depths and widths) on different “views” of the same data, which can be seen as a mathematical abstraction of the multimodal experimental setting of Ref. Huh et al. (2024). The network $A$ is trained on $\mathcal{D}_{Z_{A}}$: [...] and network $B$ is trained on $\mathcal{D}_{Z_{B}}$, [...] where $Z_{A}$ and $Z_{B}$ are arbitrary invertible matrices.
```

> [!notation]
> - $Z_{\mathrm{A}}$ — the invertible transform that turns the dataset into the input of the first network.
> - $Z_{\mathrm{B}}$ — the invertible transform that turns the dataset into the input of the second network.

## Remarks

- The condition restricts the data only through the relation between the two training sets: they are the same events with the same labels, each read through one invertible linear map. The distribution of the $x_i$ is not restricted by the relation between the two views; the theorem instead requires the labels to follow a linear map of the input plus noise that is independent of the input, with a full-rank covariance (ziyin2025proof, Section 2).
- The source notes that this is what makes the setting an abstraction of the multimodal experiments of [[huh2024platonic]]: an image and its caption are two views of one event, and the two models are trained on one or the other.
- The condition fails when the two models are trained on data that is not related by an invertible transform of one shared dataset: the source cites evidence that completely unrelated data shows no alignment (Section 1, citing Tjandrasuwita et al. 2025), and shows that adding a feature unique to each view breaks the alignment at the global minimum (Section 5).