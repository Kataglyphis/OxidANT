// Rust reads these limits at compile time and C++ includes the file, so it holds `static const int` lines only.

// Shadow cascades, one light_space matrix each.
static const int CASCADE_COUNT = 3;
// The last share of a cascade's slice that fades into the next, whose box the fit widens to hold it.
static const int CASCADE_FADE_PERCENT = 10;
// Past 5 a step moves under 2 % of near-shadow pixels while taps grow as (2r+1)^2.
static const int MAX_PCF_RADIUS = 5;

// The tiled punctual lighting's screen tiles, in pixels; LIGHT_ apart from the path tracer's dispatch tiles.
static const int LIGHT_TILE_SIZE = 16;
// A tile more lights overlap lists none and shades every light, so a dense cluster never drops one.
static const int MAX_LIGHTS_PER_TILE = 32;
// Punctual lights both renderers pack; the rest are dropped at load.
static const int MAX_PUNCTUAL_LIGHTS = 256;

// The fog's volume over the whole view, in columns, rows and slices, and the square of columns one workgroup fills.
static const int FOG_COLUMNS = 160;
static const int FOG_ROWS = 96;
static const int FOG_SLICES = 64;
static const int FOG_WORKGROUP = 8;
