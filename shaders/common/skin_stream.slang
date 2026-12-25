// Which joints move a vertex and how much; Rust's `SkinVertex`.
struct SkinVertex
{
    float4 joints;
    float4 weights;
};

// A vertex's joints from its mesh's array; a mesh without a skin binds one vertex, and none past an array's end is moved.
SkinVertex skin_of(StructuredBuffer<SkinVertex> skin, uint vertex)
{
    uint count;
    uint stride;
    skin.GetDimensions(count, stride);
    SkinVertex found;
    found.joints = float4(0.0);
    found.weights = float4(0.0);
    if (vertex < count) found = skin[vertex];
    return found;
}
