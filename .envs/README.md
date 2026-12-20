# Environment settings

Use `.example/app.env` for the initial settings and `.example/large.env` for a larger profile.
For local development, copy the settings to `.local/app.env` and run `just`.
Git ignores that local file. In a deployment, inject the values explicitly.
The service needs no credentials.

Operators can raise or lower budgets within codec and numeric representation limits.
Invalid combinations prevent startup.
`/v1/capabilities` reports active budgets and fixed codec limits in separate objects.
See [operator budgets](../docs/operations.md) for memory, tmpfs, and container sizing.

## Runtime settings

| Variable | Purpose |
| --- | --- |
| `AXOLOTL_BIND` | API listen address. |
| `AXOLOTL_WORKER` | Path to the worker executable, controlled by the operator. |
| `AXOLOTL_TEMP_ROOT` | Filesystem directory for temporary request data. |
| `RUST_LOG` | Logging configuration. |

## Request and image budgets

| Variables | Scope |
| --- | --- |
| `AXOLOTL_SOURCE_BYTES`, `AXOLOTL_REQUEST_BYTES`, `AXOLOTL_RECIPE_BYTES` | Source, full request, and recipe byte limits. |
| `AXOLOTL_INPUT_DIMENSION`, `AXOLOTL_CANVAS_PIXELS` | Maximum source side length and canvas pixel count. |
| `AXOLOTL_FRAMES`, `AXOLOTL_TOTAL_FRAME_PIXELS` | Frame count and the sum of frame pixels. |
| `AXOLOTL_DECODED_BYTES`, `AXOLOTL_WORKING_BYTES` | Cumulative decoded work and the live pixel plan. No raw frame files are stored. |
| `AXOLOTL_DURATION_MS` | Duration of one animation cycle. |
| `AXOLOTL_OUTPUTS`, `AXOLOTL_OUTPUT_BYTES`, `AXOLOTL_OUTPUT_DIMENSION` | Output count, total encoded bytes, and maximum requested side length. |
| `AXOLOTL_CONCURRENCY` | Maximum admitted requests. |
| `AXOLOTL_DEADLINE_MS`, `AXOLOTL_IDLE_MS` | Absolute wall deadline and idle timeout. |
| `AXOLOTL_CHILD_MEMORY_BYTES` | Linux child address-space limit. |
| `AXOLOTL_CHILD_CPU_SECONDS` | Linux child CPU time, independent of the wall deadline. |

## Container and build settings

`AXOLOTL_CONTAINER_MEMORY`, `AXOLOTL_TMPFS_SIZE`, `AXOLOTL_CONTAINER_CPUS`, and `AXOLOTL_CONTAINER_PIDS` configure the Compose container.

`AXOLOTL_BUILD_ID` is set at compile time. It does not come from a caller or runtime request.
An ordinary local build uses `development` as that part of its build identity.
