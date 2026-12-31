@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

const GGX_ENERGY_COEFFICIENTS_0 : array<vec2<f32>, i32(196)> = array<vec2<f32>, i32(196)>( vec2<f32>(0.037553600966930389f, 3.0516560077667236f), vec2<f32>(0.039639599621295929f, 0.65487277507781982f), vec2<f32>(0.072967797517776489f, 0.51261270046234131f), vec2<f32>(0.17118540406227112f, 0.62788808345794678f), vec2<f32>(0.30981320142745972f, 0.50604218244552612f), vec2<f32>(0.44191190600395203f, 0.40881091356277466f), vec2<f32>(0.55946820974349976f, 0.28783369064331055f), vec2<f32>(0.65159928798675537f, 0.20042069256305695f), vec2<f32>(0.70950692892074585f, 0.12844389677047729f), vec2<f32>(0.73192507028579712f, 0.082023896276950836f), vec2<f32>(0.7161983847618103f, 0.050054199993610382f), vec2<f32>(0.66943138837814331f, 0.031127000227570534f), vec2<f32>(0.59648841619491577f, 0.01862730085849762f), vec2<f32>(0.50741302967071533f, 0.012810300104320049f), vec2<f32>(-0.0093083996325731277f, -0.050965100526809692f), vec2<f32>(0.032676901668310165f, 0.88316977024078369f), vec2<f32>(0.11045809835195541f, 0.81648111343383789f), vec2<f32>(0.20676289498806f, 0.65160852670669556f), vec2<f32>(0.32054820656776428f, 0.53221142292022705f), vec2<f32>(0.4455254077911377f, 0.40326109528541565f), vec2<f32>(0.56171208620071411f, 0.2928445041179657f), vec2<f32>(0.65319478511810303f, 0.19869279861450195f), vec2<f32>(0.71095079183578491f, 0.12985430657863617f), vec2<f32>(0.7316511869430542f, 0.081501200795173645f), vec2<f32>(0.71713531017303467f, 0.050520800054073334f), vec2<f32>(0.66998302936553955f, 0.030874399468302727f), vec2<f32>(0.59695768356323242f, 0.01905369944870472f), vec2<f32>(0.50688481330871582f, 0.011363600380718708f), vec2<f32>(0.010585299693048f, 0.99188041687011719f), vec2<f32>(0.0020731999538838863f, 0.40556570887565613f), vec2<f32>(0.058628499507904053f, 0.55259382724761963f), vec2<f32>(0.16572730243206024f, 0.58792608976364136f), vec2<f32>(0.29784908890724182f, 0.50322818756103516f), vec2<f32>(0.4318917989730835f, 0.39728268980979919f), vec2<f32>(0.55288940668106079f, 0.2878929078578949f), vec2<f32>(0.64753270149230957f, 0.19779230654239655f), vec2<f32>(0.70724570751190186f, 0.12865540385246277f), vec2<f32>(0.72979277372360229f, 0.081281803548336029f), vec2<f32>(0.71553927659988403f, 0.050132200121879578f), vec2<f32>(0.66890257596969604f, 0.030810099095106125f), vec2<f32>(0.59605568647384644f, 0.018810199573636055f), vec2<f32>(0.50637918710708618f, 0.011774799786508083f), vec2<f32>(0.045746300369501114f, 1.025954008102417f), vec2<f32>(0.037434399127960205f, 0.88119810819625854f), vec2<f32>(0.044262498617172241f, 0.52496278285980225f), vec2<f32>(0.11310549825429916f, 0.46600010991096497f), vec2<f32>(0.23485749959945679f, 0.4375700056552887f), vec2<f32>(0.37963598966598511f, 0.36149460077285767f), vec2<f32>(0.51556599140167236f, 0.27323558926582336f), vec2<f32>(0.622580885887146f, 0.18986819684505463f), vec2<f32>(0.69136160612106323f, 0.12518900632858276f), vec2<f32>(0.71929609775543213f, 0.079071700572967529f), vec2<f32>(0.70917361974716187f, 0.049000799655914307f), vec2<f32>(0.66434282064437866f, 0.029954699799418449f), vec2<f32>(0.59224581718444824f, 0.018370399251580238f), vec2<f32>(0.5022997260093689f, 0.0110470000654459f), vec2<f32>(0.1206125020980835f, 0.77379542589187622f), vec2<f32>(0.12222660332918167f, 0.83616697788238525f), vec2<f32>(0.11106769740581512f, 0.74211102724075317f), vec2<f32>(0.12635010480880737f, 0.50614690780639648f), vec2<f32>(0.20402370393276215f, 0.39524701237678528f), vec2<f32>(0.32609659433364868f, 0.32315808534622192f), vec2<f32>(0.46191799640655518f, 0.24740250408649445f), vec2<f32>(0.57957160472869873f, 0.17592360079288483f), vec2<f32>(0.66025441884994507f, 0.11711639910936356f), vec2<f32>(0.69881141185760498f, 0.074622303247451782f), vec2<f32>(0.69453942775726318f, 0.046205401420593262f), vec2<f32>(0.65352827310562134f, 0.028243200853466988f), vec2<f32>(0.582955002784729f, 0.017136299982666969f), vec2<f32>(0.49382159113883972f, 0.010423099622130394f), vec2<f32>(0.26457729935646057f, 0.79617220163345337f), vec2<f32>(0.25447279214859009f, 0.71848297119140625f), vec2<f32>(0.24372699856758118f, 0.67536389827728271f), vec2<f32>(0.22911170125007629f, 0.58072292804718018f), vec2<f32>(0.24631629884243011f, 0.4128555953502655f), vec2<f32>(0.32152768969535828f, 0.3022313117980957f), vec2<f32>(0.42885839939117432f, 0.22238540649414062f), vec2<f32>(0.53810352087020874f, 0.157231405377388f), vec2<f32>(0.6227080225944519f, 0.10510919988155365f), vec2<f32>(0.66763401031494141f, 0.067231200635433197f), vec2<f32>(0.67200499773025513f, 0.041613798588514328f), vec2<f32>(0.63588422536849976f, 0.025304500013589859f), vec2<f32>(0.56762188673019409f, 0.015184500254690647f), vec2<f32>(0.47794249653816223f, 0.0090939002111554146f), vec2<f32>(0.43767940998077393f, 0.52778768539428711f), vec2<f32>(0.43497830629348755f, 0.55565857887268066f), vec2<f32>(0.42141589522361755f, 0.53836488723754883f), vec2<f32>(0.4008432924747467f, 0.49193951487541199f), vec2<f32>(0.37870550155639648f, 0.40763860940933228f), vec2<f32>(0.38813981413841248f, 0.28910300135612488f), vec2<f32>(0.44539439678192139f, 0.20043960213661194f), vec2<f32>(0.52257758378982544f, 0.13623130321502686f), vec2<f32>(0.59163397550582886f, 0.08995489776134491f), vec2<f32>(0.63798898458480835f, 0.057067699730396271f), vec2<f32>(0.64467430114746094f, 0.035208698362112045f), vec2<f32>(0.61179417371749878f, 0.021161999553442001f), vec2<f32>(0.5443912148475647f, 0.01255400013178587f), vec2<f32>(0.45556539297103882f, 0.0071943001821637154f), vec2<f32>(0.63681560754776001f, 0.37943580746650696f), vec2<f32>(0.63195270299911499f, 0.36018449068069458f), vec2<f32>(0.62122827768325806f, 0.35363009572029114f), vec2<f32>(0.59902858734130859f, 0.34027791023254395f), vec2<f32>(0.56643378734588623f, 0.30496558547019958f), vec2<f32>(0.5314096212387085f, 0.24438419938087463f), vec2<f32>(0.52357661724090576f, 0.16980840265750885f), vec2<f32>(0.5474010705947876f, 0.11221110075712204f), vec2<f32>(0.58856910467147827f, 0.071839697659015656f), vec2<f32>(0.61636549234390259f, 0.044951301068067551f), vec2<f32>(0.61752068996429443f, 0.027303200215101242f), vec2<f32>(0.58241552114486694f, 0.016233699396252632f), vec2<f32>(0.51425069570541382f, 0.0093830004334449768f), vec2<f32>(0.42317068576812744f, 0.0054049999453127384f), vec2<f32>(0.81267541646957397f, 0.17737489938735962f), vec2<f32>(0.81089460849761963f, 0.18592619895935059f), vec2<f32>(0.80203372240066528f, 0.18450069427490234f), vec2<f32>(0.78451091051101685f, 0.17923450469970703f), vec2<f32>(0.75236481428146362f, 0.17097190022468567f), vec2<f32>(0.70702672004699707f, 0.15113990008831024f), vec2<f32>(0.65327489376068115f, 0.11831910163164139f), vec2<f32>(0.62291878461837769f, 0.080542996525764465f), vec2<f32>(0.61463671922683716f, 0.051355399191379547f), vec2<f32>(0.61291992664337158f, 0.031513098627328873f), vec2<f32>(0.59584552049636841f, 0.018898999318480492f), vec2<f32>(0.5510483980178833f, 0.011001300066709518f), vec2<f32>(0.4772191047668457f, 0.0062648002058267593f), vec2<f32>(0.38401719927787781f, 0.0033825000282377005f), vec2<f32>(0.93769299983978271f, 0.067987002432346344f), vec2<f32>(0.93442130088806152f, 0.062844499945640564f), vec2<f32>(0.92932981252670288f, 0.062490198761224747f), vec2<f32>(0.91649138927459717f, 0.062854699790477753f), vec2<f32>(0.89388298988342285f, 0.061788100749254227f), vec2<f32>(0.85349130630493164f, 0.060242399573326111f), vec2<f32>(0.79553717374801636f, 0.054342899471521378f), vec2<f32>(0.72840338945388794f, 0.042959801852703094f), vec2<f32>(0.67323261499404907f, 0.029264500364661217f), vec2<f32>(0.63030177354812622f, 0.01836870051920414f), vec2<f32>(0.58399122953414917f, 0.010949400253593922f), vec2<f32>(0.5202292799949646f, 0.0063193999230861664f), vec2<f32>(0.43539279699325562f, 0.0035077000502496958f), vec2<f32>(0.33793559670448303f, 0.0019296000245958567f), vec2<f32>(0.99163192510604858f, 0.0048468997702002525f), vec2<f32>(0.99116522073745728f, 0.0079667996615171432f), vec2<f32>(0.98792862892150879f, 0.0080693000927567482f), vec2<f32>(0.98114508390426636f, 0.0078320000320672989f), vec2<f32>(0.96755552291870117f, 0.0086650997400283813f), vec2<f32>(0.94221091270446777f, 0.0096126003190875053f), vec2<f32>(0.89904522895812988f, 0.011190500110387802f), vec2<f32>(0.83300900459289551f, 0.011757499538362026f), vec2<f32>(0.75132989883422852f, 0.010313199833035469f), vec2<f32>(0.66817468404769897f, 0.0073938998393714428f), vec2<f32>(0.58449500799179077f, 0.0046966997906565666f), vec2<f32>(0.49239379167556763f, 0.0027479999698698521f), vec2<f32>(0.39069679379463196f, 0.0015397999668493867f), vec2<f32>(0.28739228844642639f, 0.00080069998512044549f), vec2<f32>(1.0003083944320679f, 0.001324899960309267f), vec2<f32>(1.0005995035171509f, -0.0010415000142529607f), vec2<f32>(0.99918842315673828f, -0.001095099956728518f), vec2<f32>(0.99662727117538452f, -0.00078689999645575881f), vec2<f32>(0.99067902565002441f, -0.00099460000637918711f), vec2<f32>(0.9789891242980957f, -0.00078649999340996146f), vec2<f32>(0.95506691932678223f, -0.00063089997274801135f), vec2<f32>(0.90853261947631836f, -4.8499998229090124e-05f), vec2<f32>(0.83005660772323608f, 0.00064739998197183013f), vec2<f32>(0.72199207544326782f, 0.0010636999504640698f), vec2<f32>(0.59814202785491943f, 0.00094429997261613607f), vec2<f32>(0.46943360567092896f, 0.00065719999838620424f), vec2<f32>(0.34491020441055298f, 0.00038939999649301171f), vec2<f32>(0.23603999614715576f, 0.00023839999630581588f), vec2<f32>(0.99982082843780518f, -0.0022625999990850687f), vec2<f32>(0.99921691417694092f, 0.00083259999519214034f), vec2<f32>(0.99951702356338501f, 0.00091000000247731805f), vec2<f32>(0.99938511848449707f, 0.00050560000818222761f), vec2<f32>(0.9986388087272644f, 0.00080109998816624284f), vec2<f32>(0.99591022729873657f, 0.00060789997223764658f), vec2<f32>(0.98590642213821411f, 0.00062870001420378685f), vec2<f32>(0.95896798372268677f, 0.00030819998937658966f), vec2<f32>(0.89731162786483765f, -5.1099999836878851e-05f), vec2<f32>(0.78470510244369507f, -0.00027940000290982425f), vec2<f32>(0.62571001052856445f, -0.00019700000120792538f), vec2<f32>(0.45251798629760742f, -0.00010209999891230837f), vec2<f32>(0.29973480105400085f, -3.3299998904112726e-05f), vec2<f32>(0.18639770150184631f, -3.4600001526996493e-05f), vec2<f32>(1.0049622058868408f, 0.0091308001428842545f), vec2<f32>(1.0013868808746338f, -0.0024170998949557543f), vec2<f32>(1.0036776065826416f, -0.0027135000564157963f), vec2<f32>(1.0048162937164307f, -0.0012006999459117651f), vec2<f32>(1.008644700050354f, -0.0023252000100910664f), vec2<f32>(1.0113898515701294f, -0.0016758999554440379f), vec2<f32>(1.0123437643051147f, -0.0019672000780701637f), vec2<f32>(0.99929207563400269f, -0.0011944000143557787f), vec2<f32>(0.95524948835372925f, -0.00035449999268166721f), vec2<f32>(0.85058838129043579f, 0.00027970000519417226f), vec2<f32>(0.6671786904335022f, 0.00011629999789875001f), vec2<f32>(0.44304949045181274f, 1.5300000086426735e-05f), vec2<f32>(0.25579911470413208f, -5.6400000175926834e-05f), vec2<f32>(0.14276920258998871f, 4.659999831346795e-05f) );
struct VectorInputs_0
{
     at_0 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_0 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_0 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_0).at_0];
    (*this_0).at_0 = (*this_0).at_0 + u32(1);
    return word_0;
}

struct PathRng_0
{
     seed_0 : u32,
     index_0 : u32,
     dimension_0 : u32,
};

fn PathRng_x24init_0( seed_1 : u32,  index_1 : u32,  dimension_1 : u32) -> PathRng_0
{
    var _S1 : PathRng_0;
    _S1.seed_0 = seed_1;
    _S1.index_0 = index_1;
    _S1.dimension_0 = dimension_1;
    return _S1;
}

fn VectorInputs_f32_0( this_1 : ptr<function, VectorInputs_0>) -> f32
{
    var _S2 : u32 = VectorInputs_u32_0(&((*this_1)));
    return (bitcast<f32>((_S2)));
}

fn VectorInputs_f32x3_0( this_2 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    return vec3<f32>(x_0, y_0, z_0);
}

fn VectorInputs_f32x4_0( this_3 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_0(&((*this_3)));
    var w_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    return vec4<f32>(xyz_0, w_0);
}

fn VectorInputs_f32x2_0( this_4 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_1 : f32 = VectorInputs_f32_0(&((*this_4)));
    var y_1 : f32 = VectorInputs_f32_0(&((*this_4)));
    return vec2<f32>(x_1, y_1);
}

struct VectorOutputs_0
{
     at_1 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_1 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn mix_bits_0( x_2 : u32) -> u32
{
    var state_0 : u32 = x_2 * u32(747796405) + u32(2891336453);
    var word_1 : u32 = ((((state_0 >> ((((state_0 >> (u32(28)))) + u32(4))))) ^ (state_0))) * u32(277803737);
    return (((word_1 >> (u32(22)))) ^ (word_1));
}

fn VectorOutputs_put_0( this_5 : ptr<function, VectorOutputs_0>,  word_2 : u32)
{
    vectorOutputs_0[(*this_5).at_1] = word_2;
    (*this_5).at_1 = (*this_5).at_1 + u32(1);
    return;
}

fn owen_scramble_0( x_3 : u32,  seed_2 : u32) -> u32
{
    var _S3 : u32 = reverseBits(x_3);
    var _S4 : u32 = (((_S3 ^ ((_S3 * u32(1025551850))))) + seed_2) * ((((seed_2 >> (u32(16)))) | (u32(1))));
    var _S5 : u32 = (_S4 ^ ((_S4 * u32(89287766))));
    return reverseBits((_S5 ^ ((_S5 * u32(1403136100)))));
}

fn sobol_second_0( index_2 : u32) -> u32
{
    var x_4 : u32 = reverseBits(index_2);
    var x_5 : u32 = (x_4 ^ (((x_4 << (u32(16))))));
    var x_6 : u32 = (x_5 ^ (((((x_5 & (u32(16711935)))) << (u32(8))))));
    var x_7 : u32 = (x_6 ^ (((((x_6 & (u32(252645135)))) << (u32(4))))));
    var x_8 : u32 = (x_7 ^ (((((x_7 & (u32(858993459)))) << (u32(2))))));
    return (x_8 ^ (((((x_8 & (u32(1431655765)))) << (u32(1))))));
}

fn path_rng_seed_0( pixel_index_0 : u32,  stream_0 : u32) -> PathRng_0
{
    return PathRng_x24init_0(mix_bits_0(pixel_index_0), stream_0, u32(0));
}

fn rng_next_0( rng_0 : ptr<function, PathRng_0>) -> f32
{
    var pair_0 : u32 = mix_bits_0((((*rng_0).seed_0) ^ ((mix_bits_0((((*rng_0).dimension_0) >> (u32(1))))))));
    var index_3 : u32 = owen_scramble_0((*rng_0).index_0, pair_0);
    var second_0 : bool = ((((*rng_0).dimension_0) & (u32(1)))) != u32(0);
    var bits_0 : u32;
    if(second_0)
    {
        bits_0 = sobol_second_0(index_3);
    }
    else
    {
        bits_0 = reverseBits(index_3);
    }
    (*rng_0).dimension_0 = (*rng_0).dimension_0 + u32(1);
    var _S6 : u32;
    if(second_0)
    {
        _S6 = u32(2);
    }
    else
    {
        _S6 = u32(1);
    }
    return f32(owen_scramble_0(bits_0, mix_bits_0((pair_0 ^ (_S6))))) / 4.294967296e+09f;
}

fn VectorOutputs_put_1( this_6 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_6)), (bitcast<u32>((value_0))));
    return;
}

fn rng_next_pair_0( rng_1 : ptr<function, PathRng_0>) -> vec2<f32>
{
    (*rng_1).dimension_0 = (*rng_1).dimension_0 + ((((*rng_1).dimension_0) & (u32(1))));
    var x_9 : f32 = rng_next_0(&((*rng_1)));
    var _S7 : f32 = rng_next_0(&((*rng_1)));
    return vec2<f32>(x_9, _S7);
}

fn VectorOutputs_put_2( this_7 : ptr<function, VectorOutputs_0>,  value_1 : vec2<f32>)
{
    VectorOutputs_put_1(&((*this_7)), value_1.x);
    VectorOutputs_put_1(&((*this_7)), value_1.y);
    return;
}

fn russian_roulette_survives_0( bounce_0 : u32,  throughput_0 : ptr<function, vec3<f32>>,  rng_2 : ptr<function, PathRng_0>) -> bool
{
    if((bounce_0 < u32(3)))
    {
        return true;
    }
    var survival_0 : f32 = clamp(max((*throughput_0).x, max((*throughput_0).y, (*throughput_0).z)), 0.05000000074505806f, 0.94999998807907104f);
    var _S8 : f32 = rng_next_0(&((*rng_2)));
    if((_S8 > survival_0))
    {
        return false;
    }
    (*throughput_0) = (*throughput_0) / vec3<f32>(survival_0);
    return true;
}

fn VectorOutputs_put_3( this_8 : ptr<function, VectorOutputs_0>,  value_2 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_8)), value_2.x);
    VectorOutputs_put_1(&((*this_8)), value_2.y);
    VectorOutputs_put_1(&((*this_8)), value_2.z);
    return;
}

fn orthonormal_basis_0( n_0 : vec3<f32>,  t_0 : ptr<function, vec3<f32>>,  b_0 : ptr<function, vec3<f32>>)
{
    var _S9 : f32 = n_0.z;
    var s_0 : f32;
    if((_S9 >= 0.0f))
    {
        s_0 = 1.0f;
    }
    else
    {
        s_0 = -1.0f;
    }
    var a_0 : f32 = -1.0f / (s_0 + _S9);
    var _S10 : f32 = n_0.x;
    var _S11 : f32 = n_0.y;
    var c_0 : f32 = _S10 * _S11 * a_0;
    (*t_0) = vec3<f32>(1.0f + s_0 * _S10 * _S10 * a_0, s_0 * c_0, - s_0 * _S10);
    (*b_0) = vec3<f32>(c_0, s_0 + _S11 * _S11 * a_0, - _S11);
    return;
}

fn cosine_direction_0( n_1 : vec3<f32>,  u_0 : vec2<f32>) -> vec3<f32>
{
    var theta_0 : f32 = 6.2831854820251465f * u_0.x;
    var z_1 : f32 = 2.0f * u_0.y - 1.0f;
    var r_0 : f32 = sqrt(max(1.0f - z_1 * z_1, 0.0f));
    var direction_0 : vec3<f32> = n_1 + vec3<f32>(r_0 * cos(theta_0), r_0 * sin(theta_0), z_1);
    var _S12 : vec3<f32>;
    if(((dot(direction_0, direction_0)) < 9.99999993922529029e-09f))
    {
        _S12 = n_1;
    }
    else
    {
        _S12 = direction_0;
    }
    return _S12;
}

fn sample_ggx_visible_normal_0( v_0 : vec3<f32>,  alpha_0 : f32,  u_1 : vec2<f32>) -> vec3<f32>
{
    var vh_0 : vec3<f32> = normalize(vec3<f32>(alpha_0 * v_0.x, alpha_0 * v_0.y, v_0.z));
    var _S13 : f32 = vh_0.x;
    var _S14 : f32 = vh_0.y;
    var length_squared_0 : f32 = _S13 * _S13 + _S14 * _S14;
    var t1_0 : vec3<f32>;
    if((length_squared_0 > 0.0f))
    {
        t1_0 = vec3<f32>(- _S14, _S13, 0.0f) / vec3<f32>(sqrt(length_squared_0));
    }
    else
    {
        t1_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var r_1 : f32 = sqrt(u_1.x);
    var phi_0 : f32 = 6.2831854820251465f * u_1.y;
    var p1_0 : f32 = r_1 * cos(phi_0);
    var s_1 : f32 = 0.5f * (1.0f + vh_0.z);
    var _S15 : f32 = 1.0f - p1_0 * p1_0;
    var p2_0 : f32 = (1.0f - s_1) * sqrt(max(_S15, 0.0f)) + s_1 * (r_1 * sin(phi_0));
    var nh_0 : vec3<f32> = vec3<f32>(p1_0) * t1_0 + vec3<f32>(p2_0) * cross(vh_0, t1_0) + vec3<f32>(sqrt(max(_S15 - p2_0 * p2_0, 0.0f))) * vh_0;
    return normalize(vec3<f32>(alpha_0 * nh_0.x, alpha_0 * nh_0.y, max(nh_0.z, 9.99999997475242708e-07f)));
}

fn ggx_visible_normal_pdf_0( n_dot_v_0 : f32,  n_dot_h_0 : f32,  alpha_1 : f32) -> f32
{
    var a2_0 : f32 = alpha_1 * alpha_1;
    var d_0 : f32 = n_dot_h_0 * n_dot_h_0 * (a2_0 - 1.0f) + 1.0f;
    return a2_0 / (3.1415927410125732f * d_0 * d_0) * (2.0f * n_dot_v_0 / (n_dot_v_0 + sqrt(a2_0 + (1.0f - a2_0) * n_dot_v_0 * n_dot_v_0))) / (4.0f * n_dot_v_0);
}

fn fresnel_schlick_0( cos_theta_0 : f32,  reflectance_0 : vec4<f32>) -> vec3<f32>
{
    var _S16 : vec3<f32> = reflectance_0.xyz;
    return _S16 + (vec3<f32>(reflectance_0.w) - _S16) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
}

fn specular_lobe_probability_0( albedo_0 : vec3<f32>,  metallic_0 : f32,  reflectance_1 : vec4<f32>,  n_dot_v_1 : f32) -> f32
{
    const LUMA_0 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var fresnel_0 : vec3<f32> = fresnel_schlick_0(n_dot_v_1, reflectance_1);
    var specular_0 : f32 = dot(fresnel_0, LUMA_0);
    return clamp(specular_0 / max(specular_0 + dot((vec3<f32>(1.0f) - fresnel_0) * vec3<f32>((1.0f - metallic_0)) * albedo_0, LUMA_0), 9.99999997475242708e-07f), 0.10000000149011612f, 1.0f);
}

fn surface_reflectance_0( albedo_1 : vec3<f32>,  metallic_1 : f32,  dielectric_0 : vec4<f32>) -> vec4<f32>
{
    return mix(dielectric_0, vec4<f32>(albedo_1, 1.0f), vec4<f32>(metallic_1));
}

fn ggx_energy_coordinates_0( n_dot_v_2 : f32,  roughness_0 : f32) -> vec2<f32>
{
    var low_0 : vec2<f32> = vec2<f32>(pow(9.9999997473787516e-05f, 0.3333333432674408f), sqrt(0.045000001788139343f));
    return (vec2<f32>(pow(clamp(n_dot_v_2, 9.9999997473787516e-05f, 1.0f), 0.3333333432674408f), sqrt(clamp(roughness_0, 0.045000001788139343f, 1.0f))) - low_0) / (vec2<f32>(1.0f) - low_0);
}

fn ggx_energy_weights_0( f_0 : f32) -> vec4<f32>
{
    var g_0 : f32 = 1.0f - f_0;
    return vec4<f32>(g_0 * g_0 * g_0, 4.0f - 6.0f * f_0 * f_0 + 3.0f * f_0 * f_0 * f_0, 4.0f - 6.0f * g_0 * g_0 + 3.0f * g_0 * g_0 * g_0, f_0 * f_0 * f_0) / vec4<f32>(6.0f);
}

fn ggx_energy_fit_0( t_1 : vec2<f32>) -> vec2<f32>
{
    var x_10 : vec2<f32> = t_1 * vec2<f32>(11.0f) + vec2<f32>(1.0f);
    var cell_0 : vec2<f32> = clamp(floor(x_10), vec2<f32>(1.0f), vec2<f32>(11.0f));
    var _S17 : f32 = cell_0.x;
    var _S18 : vec4<f32> = ggx_energy_weights_0(x_10.x - _S17);
    var _S19 : f32 = cell_0.y;
    var _S20 : vec4<f32> = ggx_energy_weights_0(x_10.y - _S19);
    var _S21 : i32 = i32(_S17 - 1.0f) * i32(14) + i32(_S19 - 1.0f);
    var _S22 : vec2<f32> = vec2<f32>(0.0f);
    var i_0 : i32 = i32(0);
    var e_0 : vec2<f32> = _S22;
    loop
    {
        if((i_0 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var j_0 : i32 = i32(0);
        var row_0 : vec2<f32> = _S22;
        loop
        {
            if((j_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var row_1 : vec2<f32> = row_0 + GGX_ENERGY_COEFFICIENTS_0[_S21 + i_0 * i32(14) + j_0] * vec2<f32>(_S20[j_0]);
            j_0 = j_0 + i32(1);
            row_0 = row_1;
        }
        var e_1 : vec2<f32> = e_0 + row_0 * vec2<f32>(_S18[i_0]);
        i_0 = i_0 + i32(1);
        e_0 = e_1;
    }
    return e_0;
}

fn ggx_energy_0( n_dot_v_3 : f32,  roughness_1 : f32) -> vec2<f32>
{
    return ggx_energy_fit_0(ggx_energy_coordinates_0(n_dot_v_3, roughness_1));
}

fn smith_k_sampled_0( roughness_2 : f32) -> f32
{
    var _S23 : f32 = max(roughness_2, 0.045000001788139343f);
    return _S23 * _S23 / 2.0f;
}

fn distribution_ggx_0( n_dot_h_1 : f32,  roughness_3 : f32) -> f32
{
    var _S24 : f32 = max(roughness_3, 0.045000001788139343f);
    var a_1 : f32 = _S24 * _S24;
    var a2_1 : f32 = a_1 * a_1;
    var denom_0 : f32 = n_dot_h_1 * n_dot_h_1 * (a2_1 - 1.0f) + 1.0f;
    return a2_1 / (3.1415927410125732f * max(denom_0 * denom_0, 9.99999968265522539e-21f));
}

fn geometry_smith_k_0( n_dot_v_4 : f32,  n_dot_l_0 : f32,  k_0 : f32) -> f32
{
    var _S25 : f32 = 1.0f - k_0;
    return n_dot_v_4 / max(n_dot_v_4 * _S25 + k_0, 9.99999997475242708e-07f) * (n_dot_l_0 / max(n_dot_l_0 * _S25 + k_0, 9.99999997475242708e-07f));
}

fn ggx_single_scatter_0( n_dot_v_5 : f32,  n_dot_l_1 : f32,  n_dot_h_2 : f32,  h_dot_v_0 : f32,  roughness_4 : f32,  reflectance_2 : vec4<f32>,  k_1 : f32) -> vec3<f32>
{
    return vec3<f32>((distribution_ggx_0(n_dot_h_2, roughness_4) * geometry_smith_k_0(n_dot_v_5, n_dot_l_1, k_1))) * fresnel_schlick_0(h_dot_v_0, reflectance_2) / vec3<f32>(max(4.0f * n_dot_v_5 * n_dot_l_1, 9.99999997475242708e-07f));
}

fn multiscatter_gain_0( energy_0 : vec2<f32>,  reflectance_3 : vec4<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f) + reflectance_3.xyz * vec3<f32>((1.0f / max(energy_0.x + energy_0.y, 0.0010000000474974513f) - 1.0f));
}

fn specular_albedo_0( energy_1 : vec2<f32>,  reflectance_4 : vec4<f32>) -> vec3<f32>
{
    return multiscatter_gain_0(energy_1, reflectance_4) * (reflectance_4.xyz * vec3<f32>(energy_1.x) + vec3<f32>((reflectance_4.w * energy_1.y)));
}

fn lambert_diffuse_0( albedo_2 : vec3<f32>) -> vec3<f32>
{
    return albedo_2 / vec3<f32>(3.1415927410125732f);
}

fn brdf_smith_k_0( n_2 : vec3<f32>,  v_1 : vec3<f32>,  l_0 : vec3<f32>,  albedo_3 : vec3<f32>,  metallic_2 : f32,  roughness_5 : f32,  reflectance_5 : vec4<f32>,  radiance_0 : vec3<f32>,  k_2 : f32,  energy_2 : vec2<f32>) -> vec3<f32>
{
    var h_0 : vec3<f32> = normalize(l_0 + v_1);
    var _S26 : f32 = max(dot(n_2, l_0), 0.0f);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_2, reflectance_5)) * vec3<f32>((1.0f - metallic_2)) * lambert_diffuse_0(albedo_3) + multiscatter_gain_0(energy_2, reflectance_5) * ggx_single_scatter_0(max(dot(n_2, v_1), 9.9999997473787516e-05f), _S26, max(dot(n_2, h_0), 0.0f), max(dot(h_0, v_1), 0.0f), max(roughness_5, 0.045000001788139343f), reflectance_5, k_2)) * radiance_0 * vec3<f32>(_S26);
}

fn brdf_sampled_0( n_3 : vec3<f32>,  v_2 : vec3<f32>,  l_1 : vec3<f32>,  albedo_4 : vec3<f32>,  metallic_3 : f32,  roughness_6 : f32,  reflectance_6 : vec4<f32>,  energy_3 : vec2<f32>) -> vec3<f32>
{
    return brdf_smith_k_0(n_3, v_2, l_1, albedo_4, metallic_3, roughness_6, reflectance_6, vec3<f32>(1.0f), smith_k_sampled_0(roughness_6), energy_3);
}

struct Bounce_0
{
     direction_1 : vec3<f32>,
     weight_0 : vec3<f32>,
     pdf_0 : f32,
};

fn bounce_towards_0( direction_2 : vec3<f32>,  n_4 : vec3<f32>,  face_normal_0 : vec3<f32>,  v_3 : vec3<f32>,  albedo_5 : vec3<f32>,  metallic_4 : f32,  roughness_7 : f32,  reflectance_7 : vec4<f32>,  energy_4 : vec2<f32>) -> Bounce_0
{
    var o_0 : Bounce_0;
    var _S27 : vec3<f32> = normalize(direction_2);
    o_0.direction_1 = _S27;
    o_0.weight_0 = vec3<f32>(0.0f);
    o_0.pdf_0 = 0.0f;
    var n_dot_l_2 : f32 = dot(n_4, _S27);
    var _S28 : bool;
    if((n_dot_l_2 <= 0.0f))
    {
        _S28 = true;
    }
    else
    {
        _S28 = ((dot(face_normal_0, o_0.direction_1)) <= 0.0f);
    }
    if(_S28)
    {
        return o_0;
    }
    var _S29 : f32 = max(dot(n_4, v_3), 9.9999997473787516e-05f);
    var specular_1 : f32 = specular_lobe_probability_0(albedo_5, metallic_4, reflectance_7, _S29);
    var _S30 : f32 = specular_1 * ggx_visible_normal_pdf_0(_S29, max(dot(n_4, normalize(v_3 + o_0.direction_1)), 0.0f), roughness_7 * roughness_7) + (1.0f - specular_1) * n_dot_l_2 / 3.1415927410125732f;
    o_0.pdf_0 = _S30;
    o_0.weight_0 = brdf_sampled_0(n_4, v_3, o_0.direction_1, albedo_5, metallic_4, roughness_7, reflectance_7, energy_4) / vec3<f32>(max(_S30, 9.99999997475242708e-07f));
    return o_0;
}

fn sample_bounce_0( n_5 : vec3<f32>,  face_normal_1 : vec3<f32>,  v_4 : vec3<f32>,  albedo_6 : vec3<f32>,  metallic_5 : f32,  roughness_8 : f32,  reflectance_8 : vec4<f32>,  energy_5 : vec2<f32>,  rng_3 : ptr<function, PathRng_0>) -> Bounce_0
{
    var specular_2 : f32 = specular_lobe_probability_0(albedo_6, metallic_5, reflectance_8, max(dot(n_5, v_4), 9.9999997473787516e-05f));
    var alpha_2 : f32 = roughness_8 * roughness_8;
    var t_2 : vec3<f32>;
    var b_1 : vec3<f32>;
    orthonormal_basis_0(n_5, &(t_2), &(b_1));
    var _S31 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
    var u_2 : vec2<f32> = _S31;
    var glossy_0 : bool = ((_S31.x) < specular_2);
    var _S32 : f32;
    if(glossy_0)
    {
        _S32 = u_2.x / specular_2;
    }
    else
    {
        _S32 = (u_2.x - specular_2) / (1.0f - specular_2);
    }
    u_2[i32(0)] = _S32;
    var direction_3 : vec3<f32>;
    if(glossy_0)
    {
        var h_1 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_4, t_2), dot(v_4, b_1), dot(v_4, n_5)), alpha_2, u_2);
        direction_3 = reflect(- v_4, vec3<f32>(h_1.x) * t_2 + vec3<f32>(h_1.y) * b_1 + vec3<f32>(h_1.z) * n_5);
    }
    else
    {
        direction_3 = cosine_direction_0(n_5, u_2);
    }
    return bounce_towards_0(direction_3, n_5, face_normal_1, v_4, albedo_6, metallic_5, roughness_8, reflectance_8, energy_5);
}

fn power_heuristic_0( pdf_1 : f32,  other_0 : f32) -> f32
{
    if((other_0 <= 0.0f))
    {
        return 1.0f;
    }
    var _S33 : f32 = max(pdf_1, other_0);
    var a_2 : f32 = pdf_1 / _S33;
    var b_2 : f32 = other_0 / _S33;
    var _S34 : f32 = a_2 * a_2;
    return _S34 / (_S34 + b_2 * b_2);
}

fn drawn_index_0( u_3 : f32,  count_0 : u32) -> u32
{
    return min(u32(u_3 * f32(count_0)), count_0 - u32(1));
}

@compute
@workgroup_size(1, 1, 1)
fn path_estimator_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S35 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S35);
    var pixel_index_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var stream_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var seed_3 : u32 = VectorInputs_u32_0(&(inputs_1));
    var index_4 : u32 = VectorInputs_u32_0(&(inputs_1));
    var _S36 : u32 = VectorInputs_u32_0(&(inputs_1));
    var rng_4 : PathRng_0 = PathRng_x24init_0(seed_3, index_4, _S36);
    var bounce_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var throughput_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var n_6 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var face_normal_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var v_5 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var albedo_7 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var metallic_6 : f32 = VectorInputs_f32_0(&(inputs_1));
    var roughness_9 : f32 = VectorInputs_f32_0(&(inputs_1));
    var f0_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var dielectric_1 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var local_v_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var alpha_3 : f32 = VectorInputs_f32_0(&(inputs_1));
    var u_4 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var n_dot_v_6 : f32 = VectorInputs_f32_0(&(inputs_1));
    var n_dot_h_3 : f32 = VectorInputs_f32_0(&(inputs_1));
    var pdfs_0 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var towards_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var count_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var pick_0 : f32 = VectorInputs_f32_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S35);
    VectorOutputs_put_0(&(outputs_1), mix_bits_0(pixel_index_1));
    VectorOutputs_put_0(&(outputs_1), owen_scramble_0(index_4, seed_3));
    VectorOutputs_put_0(&(outputs_1), sobol_second_0(index_4));
    var seeded_0 : PathRng_0 = path_rng_seed_0(pixel_index_1, stream_1);
    VectorOutputs_put_0(&(outputs_1), seeded_0.seed_0);
    VectorOutputs_put_0(&(outputs_1), seeded_0.index_0);
    VectorOutputs_put_0(&(outputs_1), seeded_0.dimension_0);
    var drawn_rng_0 : PathRng_0 = rng_4;
    var drawn_0 : f32 = rng_next_0(&(drawn_rng_0));
    VectorOutputs_put_1(&(outputs_1), drawn_0);
    VectorOutputs_put_0(&(outputs_1), drawn_rng_0.dimension_0);
    var pair_rng_0 : PathRng_0 = rng_4;
    var _S37 : vec2<f32> = rng_next_pair_0(&(pair_rng_0));
    VectorOutputs_put_2(&(outputs_1), _S37);
    VectorOutputs_put_0(&(outputs_1), pair_rng_0.dimension_0);
    var roulette_rng_0 : PathRng_0 = rng_4;
    var kept_0 : vec3<f32> = throughput_1;
    var alive_0 : bool = russian_roulette_survives_0(bounce_1, &(kept_0), &(roulette_rng_0));
    var _S38 : u32;
    if(alive_0)
    {
        _S38 = u32(1);
    }
    else
    {
        _S38 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S38);
    VectorOutputs_put_3(&(outputs_1), kept_0);
    VectorOutputs_put_0(&(outputs_1), roulette_rng_0.dimension_0);
    var t_3 : vec3<f32>;
    var b_3 : vec3<f32>;
    orthonormal_basis_0(n_6, &(t_3), &(b_3));
    VectorOutputs_put_3(&(outputs_1), t_3);
    VectorOutputs_put_3(&(outputs_1), b_3);
    VectorOutputs_put_3(&(outputs_1), cosine_direction_0(n_6, u_4));
    VectorOutputs_put_3(&(outputs_1), sample_ggx_visible_normal_0(local_v_0, alpha_3, u_4));
    VectorOutputs_put_1(&(outputs_1), ggx_visible_normal_pdf_0(n_dot_v_6, n_dot_h_3, alpha_3));
    VectorOutputs_put_1(&(outputs_1), specular_lobe_probability_0(albedo_7, metallic_6, vec4<f32>(f0_0, dielectric_1.w), n_dot_v_6));
    var bounce_rng_0 : PathRng_0 = rng_4;
    var reflectance_9 : vec4<f32> = surface_reflectance_0(albedo_7, metallic_6, dielectric_1);
    var energy_6 : vec2<f32> = ggx_energy_0(dot(n_6, v_5), roughness_9);
    var next_0 : Bounce_0 = sample_bounce_0(n_6, face_normal_2, v_5, albedo_7, metallic_6, roughness_9, reflectance_9, energy_6, &(bounce_rng_0));
    VectorOutputs_put_3(&(outputs_1), next_0.direction_1);
    VectorOutputs_put_3(&(outputs_1), next_0.weight_0);
    VectorOutputs_put_1(&(outputs_1), next_0.pdf_0);
    VectorOutputs_put_0(&(outputs_1), bounce_rng_0.dimension_0);
    VectorOutputs_put_1(&(outputs_1), power_heuristic_0(pdfs_0.x, pdfs_0.y));
    var given_0 : Bounce_0 = bounce_towards_0(towards_0, n_6, face_normal_2, v_5, albedo_7, metallic_6, roughness_9, reflectance_9, energy_6);
    VectorOutputs_put_3(&(outputs_1), given_0.direction_1);
    VectorOutputs_put_3(&(outputs_1), given_0.weight_0);
    VectorOutputs_put_1(&(outputs_1), given_0.pdf_0);
    VectorOutputs_put_0(&(outputs_1), drawn_index_0(pick_0, count_1));
    return;
}

