@binding(1) @group(0) var<storage, read> furnaceCells_0 : array<vec4<f32>>;

struct FurnaceSurface_std430_0
{
    @align(16) normal_0 : vec4<f32>,
    @align(16) vertex_normal_0 : vec4<f32>,
    @align(16) view_0 : vec4<f32>,
    @align(16) lobes_0 : vec4<f32>,
    @align(16) sheen_0 : vec4<f32>,
    @align(16) glass_0 : vec4<f32>,
};

@binding(0) @group(0) var<storage, read> furnaceSurfaces_0 : array<FurnaceSurface_std430_0>;

@binding(2) @group(0) var<storage, read_write> furnaceResults_0 : array<vec4<f32>>;

struct FurnaceTable_0
{
     edge_0 : u32,
};

fn FurnaceTable_sky_table_edge_0( this_0 : FurnaceTable_0) -> u32
{
    return this_0.edge_0;
}

fn FurnaceTable_sky_table_yaw_0( this_1 : FurnaceTable_0) -> f32
{
    return 0.0f;
}

fn turn_about_up_0( dir_0 : vec3<f32>,  yaw_0 : f32) -> vec3<f32>
{
    var c_0 : f32 = cos(yaw_0);
    var s_0 : f32 = sin(yaw_0);
    var _S1 : f32 = dir_0.x;
    var _S2 : f32 = dir_0.z;
    return vec3<f32>(c_0 * _S1 + s_0 * _S2, dir_0.y, c_0 * _S2 - s_0 * _S1);
}

struct CubePlace_0
{
     face_0 : u32,
     uv_0 : vec2<f32>,
};

fn cube_place_0( dir_1 : vec3<f32>) -> CubePlace_0
{
    var along_0 : vec3<f32> = abs(dir_1);
    var o_0 : CubePlace_0;
    var _S3 : f32 = along_0.x;
    var _S4 : f32 = along_0.y;
    var _S5 : bool;
    if((_S3 >= _S4))
    {
        _S5 = (_S3 >= (along_0.z));
    }
    else
    {
        _S5 = false;
    }
    var _S6 : u32;
    var _S7 : f32;
    var at_0 : vec2<f32>;
    if(_S5)
    {
        var _S8 : bool = ((dir_1.x) > 0.0f);
        if(_S8)
        {
            _S6 = u32(0);
        }
        else
        {
            _S6 = u32(1);
        }
        o_0.face_0 = _S6;
        if(_S8)
        {
            _S7 = - dir_1.z;
        }
        else
        {
            _S7 = dir_1.z;
        }
        at_0 = vec2<f32>(_S7, - dir_1.y) / vec2<f32>(_S3);
    }
    else
    {
        var _S9 : f32 = along_0.z;
        if((_S4 >= _S9))
        {
            var _S10 : bool = ((dir_1.y) > 0.0f);
            if(_S10)
            {
                _S6 = u32(2);
            }
            else
            {
                _S6 = u32(3);
            }
            o_0.face_0 = _S6;
            var _S11 : f32 = dir_1.x;
            if(_S10)
            {
                _S7 = dir_1.z;
            }
            else
            {
                _S7 = - dir_1.z;
            }
            at_0 = vec2<f32>(_S11, _S7) / vec2<f32>(_S4);
        }
        else
        {
            var _S12 : bool = ((dir_1.z) > 0.0f);
            if(_S12)
            {
                _S6 = u32(4);
            }
            else
            {
                _S6 = u32(5);
            }
            o_0.face_0 = _S6;
            if(_S12)
            {
                _S7 = dir_1.x;
            }
            else
            {
                _S7 = - dir_1.x;
            }
            at_0 = vec2<f32>(_S7, - dir_1.y) / vec2<f32>(_S9);
        }
    }
    var _S13 : vec2<f32> = vec2<f32>(0.5f);
    o_0.uv_0 = _S13 * at_0 + _S13;
    return o_0;
}

fn FurnaceTable_sky_table_cell_0( this_2 : FurnaceTable_0,  index_0 : u32) -> vec4<f32>
{
    return furnaceCells_0[index_0];
}

fn sky_cell_density_0( share_0 : f32,  uv_1 : vec2<f32>) -> f32
{
    var at_1 : vec2<f32> = vec2<f32>(2.0f) * uv_1 - vec2<f32>(1.0f);
    var squared_0 : f32 = 1.0f + dot(at_1, at_1);
    return share_0 * squared_0 * sqrt(squared_0) / 24.0f;
}

fn sky_table_pdf_0( table_0 : FurnaceTable_0,  dir_2 : vec3<f32>) -> f32
{
    var edge_1 : u32 = FurnaceTable_sky_table_edge_0(table_0);
    if(edge_1 == u32(0))
    {
        return 0.0f;
    }
    var place_0 : CubePlace_0 = cube_place_0(turn_about_up_0(dir_2, FurnaceTable_sky_table_yaw_0(table_0)));
    var _S14 : vec2<u32> = min(vec2<u32>(place_0.uv_0 * vec2<f32>(f32(edge_1))), vec2<u32>((edge_1 - u32(1))));
    return sky_cell_density_0(FurnaceTable_sky_table_cell_0(table_0, (place_0.face_0 * edge_1 + _S14.y) * edge_1 + _S14.x).z, place_0.uv_0);
}

struct SkyDraw_0
{
     direction_0 : vec3<f32>,
     pdf_0 : f32,
};

fn cube_direction_0( face_1 : u32,  uv_2 : vec2<f32>) -> vec3<f32>
{
    var a_0 : f32 = 2.0f * uv_2.x - 1.0f;
    var b_0 : f32 = 1.0f - 2.0f * uv_2.y;
    var dir_3 : vec3<f32>;
    switch(face_1)
    {
    case u32(0):
        {
            dir_3 = vec3<f32>(1.0f, b_0, - a_0);
        }
    case u32(1):
        {
            dir_3 = vec3<f32>(-1.0f, b_0, a_0);
        }
    case u32(2):
        {
            dir_3 = vec3<f32>(a_0, 1.0f, - b_0);
        }
    case u32(3):
        {
            dir_3 = vec3<f32>(a_0, -1.0f, b_0);
        }
    case u32(4):
        {
            dir_3 = vec3<f32>(a_0, b_0, 1.0f);
        }
    default :
        {
            dir_3 = vec3<f32>(- a_0, b_0, -1.0f);
        }
    }
    return normalize(dir_3);
}

fn draw_sky_0( table_1 : FurnaceTable_0,  pick_0 : vec2<f32>,  within_0 : vec2<f32>) -> SkyDraw_0
{
    var edge_2 : u32 = FurnaceTable_sky_table_edge_0(table_1);
    var cells_0 : u32 = u32(6) * edge_2 * edge_2;
    var _S15 : u32 = min(u32(pick_0.x * f32(cells_0)), cells_0 - u32(1));
    var cell_0 : vec4<f32> = FurnaceTable_sky_table_cell_0(table_1, _S15);
    var kept_0 : bool = ((pick_0.y) < (cell_0.x));
    var index_1 : u32;
    if(!kept_0)
    {
        index_1 = u32(cell_0.y);
    }
    else
    {
        index_1 = _S15;
    }
    var row_0 : u32 = index_1 / edge_2;
    var _S16 : u32 = index_1 % edge_2;
    var _S17 : f32 = f32(_S16);
    var _S18 : u32 = row_0 % edge_2;
    var uv_3 : vec2<f32> = (vec2<f32>(_S17, f32(_S18)) + within_0) / vec2<f32>(f32(edge_2));
    var o_1 : SkyDraw_0;
    var _S19 : u32 = row_0 / edge_2;
    o_1.direction_0 = turn_about_up_0(cube_direction_0(_S19, uv_3), - FurnaceTable_sky_table_yaw_0(table_1));
    var _S20 : f32;
    if(kept_0)
    {
        _S20 = cell_0.z;
    }
    else
    {
        _S20 = cell_0.w;
    }
    o_1.pdf_0 = sky_cell_density_0(_S20, uv_3);
    return o_1;
}

const GGX_ENERGY_COEFFICIENTS_0 : array<vec2<f32>, i32(196)> = array<vec2<f32>, i32(196)>( vec2<f32>(0.037553600966930389f, 3.0516560077667236f), vec2<f32>(0.039639599621295929f, 0.65487277507781982f), vec2<f32>(0.072967797517776489f, 0.51261270046234131f), vec2<f32>(0.17118540406227112f, 0.62788808345794678f), vec2<f32>(0.30981320142745972f, 0.50604218244552612f), vec2<f32>(0.44191190600395203f, 0.40881091356277466f), vec2<f32>(0.55946820974349976f, 0.28783369064331055f), vec2<f32>(0.65159928798675537f, 0.20042069256305695f), vec2<f32>(0.70950692892074585f, 0.12844389677047729f), vec2<f32>(0.73192507028579712f, 0.082023896276950836f), vec2<f32>(0.7161983847618103f, 0.050054199993610382f), vec2<f32>(0.66943138837814331f, 0.031127000227570534f), vec2<f32>(0.59648841619491577f, 0.01862730085849762f), vec2<f32>(0.50741302967071533f, 0.012810300104320049f), vec2<f32>(-0.0093083996325731277f, -0.050965100526809692f), vec2<f32>(0.032676901668310165f, 0.88316977024078369f), vec2<f32>(0.11045809835195541f, 0.81648111343383789f), vec2<f32>(0.20676289498806f, 0.65160852670669556f), vec2<f32>(0.32054820656776428f, 0.53221142292022705f), vec2<f32>(0.4455254077911377f, 0.40326109528541565f), vec2<f32>(0.56171208620071411f, 0.2928445041179657f), vec2<f32>(0.65319478511810303f, 0.19869279861450195f), vec2<f32>(0.71095079183578491f, 0.12985430657863617f), vec2<f32>(0.7316511869430542f, 0.081501200795173645f), vec2<f32>(0.71713531017303467f, 0.050520800054073334f), vec2<f32>(0.66998302936553955f, 0.030874399468302727f), vec2<f32>(0.59695768356323242f, 0.01905369944870472f), vec2<f32>(0.50688481330871582f, 0.011363600380718708f), vec2<f32>(0.010585299693048f, 0.99188041687011719f), vec2<f32>(0.0020731999538838863f, 0.40556570887565613f), vec2<f32>(0.058628499507904053f, 0.55259382724761963f), vec2<f32>(0.16572730243206024f, 0.58792608976364136f), vec2<f32>(0.29784908890724182f, 0.50322818756103516f), vec2<f32>(0.4318917989730835f, 0.39728268980979919f), vec2<f32>(0.55288940668106079f, 0.2878929078578949f), vec2<f32>(0.64753270149230957f, 0.19779230654239655f), vec2<f32>(0.70724570751190186f, 0.12865540385246277f), vec2<f32>(0.72979277372360229f, 0.081281803548336029f), vec2<f32>(0.71553927659988403f, 0.050132200121879578f), vec2<f32>(0.66890257596969604f, 0.030810099095106125f), vec2<f32>(0.59605568647384644f, 0.018810199573636055f), vec2<f32>(0.50637918710708618f, 0.011774799786508083f), vec2<f32>(0.045746300369501114f, 1.025954008102417f), vec2<f32>(0.037434399127960205f, 0.88119810819625854f), vec2<f32>(0.044262498617172241f, 0.52496278285980225f), vec2<f32>(0.11310549825429916f, 0.46600010991096497f), vec2<f32>(0.23485749959945679f, 0.4375700056552887f), vec2<f32>(0.37963598966598511f, 0.36149460077285767f), vec2<f32>(0.51556599140167236f, 0.27323558926582336f), vec2<f32>(0.622580885887146f, 0.18986819684505463f), vec2<f32>(0.69136160612106323f, 0.12518900632858276f), vec2<f32>(0.71929609775543213f, 0.079071700572967529f), vec2<f32>(0.70917361974716187f, 0.049000799655914307f), vec2<f32>(0.66434282064437866f, 0.029954699799418449f), vec2<f32>(0.59224581718444824f, 0.018370399251580238f), vec2<f32>(0.5022997260093689f, 0.0110470000654459f), vec2<f32>(0.1206125020980835f, 0.77379542589187622f), vec2<f32>(0.12222660332918167f, 0.83616697788238525f), vec2<f32>(0.11106769740581512f, 0.74211102724075317f), vec2<f32>(0.12635010480880737f, 0.50614690780639648f), vec2<f32>(0.20402370393276215f, 0.39524701237678528f), vec2<f32>(0.32609659433364868f, 0.32315808534622192f), vec2<f32>(0.46191799640655518f, 0.24740250408649445f), vec2<f32>(0.57957160472869873f, 0.17592360079288483f), vec2<f32>(0.66025441884994507f, 0.11711639910936356f), vec2<f32>(0.69881141185760498f, 0.074622303247451782f), vec2<f32>(0.69453942775726318f, 0.046205401420593262f), vec2<f32>(0.65352827310562134f, 0.028243200853466988f), vec2<f32>(0.582955002784729f, 0.017136299982666969f), vec2<f32>(0.49382159113883972f, 0.010423099622130394f), vec2<f32>(0.26457729935646057f, 0.79617220163345337f), vec2<f32>(0.25447279214859009f, 0.71848297119140625f), vec2<f32>(0.24372699856758118f, 0.67536389827728271f), vec2<f32>(0.22911170125007629f, 0.58072292804718018f), vec2<f32>(0.24631629884243011f, 0.4128555953502655f), vec2<f32>(0.32152768969535828f, 0.3022313117980957f), vec2<f32>(0.42885839939117432f, 0.22238540649414062f), vec2<f32>(0.53810352087020874f, 0.157231405377388f), vec2<f32>(0.6227080225944519f, 0.10510919988155365f), vec2<f32>(0.66763401031494141f, 0.067231200635433197f), vec2<f32>(0.67200499773025513f, 0.041613798588514328f), vec2<f32>(0.63588422536849976f, 0.025304500013589859f), vec2<f32>(0.56762188673019409f, 0.015184500254690647f), vec2<f32>(0.47794249653816223f, 0.0090939002111554146f), vec2<f32>(0.43767940998077393f, 0.52778768539428711f), vec2<f32>(0.43497830629348755f, 0.55565857887268066f), vec2<f32>(0.42141589522361755f, 0.53836488723754883f), vec2<f32>(0.4008432924747467f, 0.49193951487541199f), vec2<f32>(0.37870550155639648f, 0.40763860940933228f), vec2<f32>(0.38813981413841248f, 0.28910300135612488f), vec2<f32>(0.44539439678192139f, 0.20043960213661194f), vec2<f32>(0.52257758378982544f, 0.13623130321502686f), vec2<f32>(0.59163397550582886f, 0.08995489776134491f), vec2<f32>(0.63798898458480835f, 0.057067699730396271f), vec2<f32>(0.64467430114746094f, 0.035208698362112045f), vec2<f32>(0.61179417371749878f, 0.021161999553442001f), vec2<f32>(0.5443912148475647f, 0.01255400013178587f), vec2<f32>(0.45556539297103882f, 0.0071943001821637154f), vec2<f32>(0.63681560754776001f, 0.37943580746650696f), vec2<f32>(0.63195270299911499f, 0.36018449068069458f), vec2<f32>(0.62122827768325806f, 0.35363009572029114f), vec2<f32>(0.59902858734130859f, 0.34027791023254395f), vec2<f32>(0.56643378734588623f, 0.30496558547019958f), vec2<f32>(0.5314096212387085f, 0.24438419938087463f), vec2<f32>(0.52357661724090576f, 0.16980840265750885f), vec2<f32>(0.5474010705947876f, 0.11221110075712204f), vec2<f32>(0.58856910467147827f, 0.071839697659015656f), vec2<f32>(0.61636549234390259f, 0.044951301068067551f), vec2<f32>(0.61752068996429443f, 0.027303200215101242f), vec2<f32>(0.58241552114486694f, 0.016233699396252632f), vec2<f32>(0.51425069570541382f, 0.0093830004334449768f), vec2<f32>(0.42317068576812744f, 0.0054049999453127384f), vec2<f32>(0.81267541646957397f, 0.17737489938735962f), vec2<f32>(0.81089460849761963f, 0.18592619895935059f), vec2<f32>(0.80203372240066528f, 0.18450069427490234f), vec2<f32>(0.78451091051101685f, 0.17923450469970703f), vec2<f32>(0.75236481428146362f, 0.17097190022468567f), vec2<f32>(0.70702672004699707f, 0.15113990008831024f), vec2<f32>(0.65327489376068115f, 0.11831910163164139f), vec2<f32>(0.62291878461837769f, 0.080542996525764465f), vec2<f32>(0.61463671922683716f, 0.051355399191379547f), vec2<f32>(0.61291992664337158f, 0.031513098627328873f), vec2<f32>(0.59584552049636841f, 0.018898999318480492f), vec2<f32>(0.5510483980178833f, 0.011001300066709518f), vec2<f32>(0.4772191047668457f, 0.0062648002058267593f), vec2<f32>(0.38401719927787781f, 0.0033825000282377005f), vec2<f32>(0.93769299983978271f, 0.067987002432346344f), vec2<f32>(0.93442130088806152f, 0.062844499945640564f), vec2<f32>(0.92932981252670288f, 0.062490198761224747f), vec2<f32>(0.91649138927459717f, 0.062854699790477753f), vec2<f32>(0.89388298988342285f, 0.061788100749254227f), vec2<f32>(0.85349130630493164f, 0.060242399573326111f), vec2<f32>(0.79553717374801636f, 0.054342899471521378f), vec2<f32>(0.72840338945388794f, 0.042959801852703094f), vec2<f32>(0.67323261499404907f, 0.029264500364661217f), vec2<f32>(0.63030177354812622f, 0.01836870051920414f), vec2<f32>(0.58399122953414917f, 0.010949400253593922f), vec2<f32>(0.5202292799949646f, 0.0063193999230861664f), vec2<f32>(0.43539279699325562f, 0.0035077000502496958f), vec2<f32>(0.33793559670448303f, 0.0019296000245958567f), vec2<f32>(0.99163192510604858f, 0.0048468997702002525f), vec2<f32>(0.99116522073745728f, 0.0079667996615171432f), vec2<f32>(0.98792862892150879f, 0.0080693000927567482f), vec2<f32>(0.98114508390426636f, 0.0078320000320672989f), vec2<f32>(0.96755552291870117f, 0.0086650997400283813f), vec2<f32>(0.94221091270446777f, 0.0096126003190875053f), vec2<f32>(0.89904522895812988f, 0.011190500110387802f), vec2<f32>(0.83300900459289551f, 0.011757499538362026f), vec2<f32>(0.75132989883422852f, 0.010313199833035469f), vec2<f32>(0.66817468404769897f, 0.0073938998393714428f), vec2<f32>(0.58449500799179077f, 0.0046966997906565666f), vec2<f32>(0.49239379167556763f, 0.0027479999698698521f), vec2<f32>(0.39069679379463196f, 0.0015397999668493867f), vec2<f32>(0.28739228844642639f, 0.00080069998512044549f), vec2<f32>(1.0003083944320679f, 0.001324899960309267f), vec2<f32>(1.0005995035171509f, -0.0010415000142529607f), vec2<f32>(0.99918842315673828f, -0.001095099956728518f), vec2<f32>(0.99662727117538452f, -0.00078689999645575881f), vec2<f32>(0.99067902565002441f, -0.00099460000637918711f), vec2<f32>(0.9789891242980957f, -0.00078649999340996146f), vec2<f32>(0.95506691932678223f, -0.00063089997274801135f), vec2<f32>(0.90853261947631836f, -4.8499998229090124e-05f), vec2<f32>(0.83005660772323608f, 0.00064739998197183013f), vec2<f32>(0.72199207544326782f, 0.0010636999504640698f), vec2<f32>(0.59814202785491943f, 0.00094429997261613607f), vec2<f32>(0.46943360567092896f, 0.00065719999838620424f), vec2<f32>(0.34491020441055298f, 0.00038939999649301171f), vec2<f32>(0.23603999614715576f, 0.00023839999630581588f), vec2<f32>(0.99982082843780518f, -0.0022625999990850687f), vec2<f32>(0.99921691417694092f, 0.00083259999519214034f), vec2<f32>(0.99951702356338501f, 0.00091000000247731805f), vec2<f32>(0.99938511848449707f, 0.00050560000818222761f), vec2<f32>(0.9986388087272644f, 0.00080109998816624284f), vec2<f32>(0.99591022729873657f, 0.00060789997223764658f), vec2<f32>(0.98590642213821411f, 0.00062870001420378685f), vec2<f32>(0.95896798372268677f, 0.00030819998937658966f), vec2<f32>(0.89731162786483765f, -5.1099999836878851e-05f), vec2<f32>(0.78470510244369507f, -0.00027940000290982425f), vec2<f32>(0.62571001052856445f, -0.00019700000120792538f), vec2<f32>(0.45251798629760742f, -0.00010209999891230837f), vec2<f32>(0.29973480105400085f, -3.3299998904112726e-05f), vec2<f32>(0.18639770150184631f, -3.4600001526996493e-05f), vec2<f32>(1.0049622058868408f, 0.0091308001428842545f), vec2<f32>(1.0013868808746338f, -0.0024170998949557543f), vec2<f32>(1.0036776065826416f, -0.0027135000564157963f), vec2<f32>(1.0048162937164307f, -0.0012006999459117651f), vec2<f32>(1.008644700050354f, -0.0023252000100910664f), vec2<f32>(1.0113898515701294f, -0.0016758999554440379f), vec2<f32>(1.0123437643051147f, -0.0019672000780701637f), vec2<f32>(0.99929207563400269f, -0.0011944000143557787f), vec2<f32>(0.95524948835372925f, -0.00035449999268166721f), vec2<f32>(0.85058838129043579f, 0.00027970000519417226f), vec2<f32>(0.6671786904335022f, 0.00011629999789875001f), vec2<f32>(0.44304949045181274f, 1.5300000086426735e-05f), vec2<f32>(0.25579911470413208f, -5.6400000175926834e-05f), vec2<f32>(0.14276920258998871f, 4.659999831346795e-05f) );
fn furnace_table_0() -> FurnaceTable_0
{
    var _S21 : vec2<u32> = vec2<u32>(arrayLength(&furnaceCells_0), 16);
    var table_2 : FurnaceTable_0;
    table_2.edge_0 = u32(sqrt(f32(_S21.x) / 6.0f) + 0.5f);
    return table_2;
}

struct SurfaceLayers_0
{
     coat_0 : f32,
     coat_roughness_0 : f32,
     coat_normal_0 : vec3<f32>,
     coat_energy_0 : vec2<f32>,
     sheen_1 : vec3<f32>,
     sheen_roughness_0 : f32,
     sheen_seen_0 : f32,
     anisotropy_0 : f32,
     stretch_0 : vec3<f32>,
     stretch_alpha_0 : vec2<f32>,
     transmission_0 : f32,
     through_alpha_0 : f32,
     thickness_0 : f32,
     bend_0 : f32,
     absorption_0 : vec3<f32>,
     through_0 : vec3<f32>,
     film_0 : f32,
     film_ior_0 : f32,
     film_thickness_0 : f32,
     film_seen_0 : vec4<f32>,
};

fn no_layers_0() -> SurfaceLayers_0
{
    var layers_0 : SurfaceLayers_0;
    layers_0.coat_0 = 0.0f;
    layers_0.coat_roughness_0 = 0.0f;
    var _S22 : vec3<f32> = vec3<f32>(0.0f);
    layers_0.coat_normal_0 = _S22;
    var _S23 : vec2<f32> = vec2<f32>(0.0f);
    layers_0.coat_energy_0 = _S23;
    layers_0.sheen_1 = _S22;
    layers_0.sheen_roughness_0 = 0.0f;
    layers_0.sheen_seen_0 = 0.0f;
    layers_0.anisotropy_0 = 0.0f;
    layers_0.stretch_0 = _S22;
    layers_0.stretch_alpha_0 = _S23;
    layers_0.transmission_0 = 0.0f;
    layers_0.through_alpha_0 = 0.0f;
    layers_0.thickness_0 = 0.0f;
    layers_0.bend_0 = 1.0f;
    layers_0.absorption_0 = _S22;
    layers_0.through_0 = _S22;
    layers_0.film_0 = 0.0f;
    layers_0.film_ior_0 = 1.0f;
    layers_0.film_thickness_0 = 0.0f;
    layers_0.film_seen_0 = vec4<f32>(0.0f);
    return layers_0;
}

fn normalize_or_0( v_0 : vec3<f32>,  fallback_0 : vec3<f32>) -> vec3<f32>
{
    var _S24 : vec3<f32>;
    if(((dot(v_0, v_0)) > 1.00000000317107685e-30f))
    {
        _S24 = normalize(v_0);
    }
    else
    {
        _S24 = fallback_0;
    }
    return _S24;
}

fn material_layers_0( lobes_1 : vec4<f32>,  sheen_2 : vec4<f32>,  normal_1 : vec3<f32>,  tangent_0 : vec4<f32>,  front_face_0 : bool) -> SurfaceLayers_0
{
    var layers_1 : SurfaceLayers_0 = no_layers_0();
    layers_1.coat_0 = lobes_1.x;
    layers_1.coat_roughness_0 = max(lobes_1.y, 0.045000001788139343f);
    var _S25 : vec3<f32>;
    if(front_face_0)
    {
        _S25 = normal_1;
    }
    else
    {
        _S25 = - normal_1;
    }
    layers_1.coat_normal_0 = _S25;
    layers_1.sheen_1 = sheen_2.xyz;
    layers_1.sheen_roughness_0 = max(sheen_2.w, 0.070000000298023224f);
    layers_1.anisotropy_0 = lobes_1.z;
    var _S26 : vec3<f32> = tangent_0.xyz;
    var t_0 : vec3<f32> = normalize_or_0(_S26 - normal_1 * vec3<f32>(dot(normal_1, _S26)), vec3<f32>(0.0f));
    var _S27 : f32 = lobes_1.w;
    layers_1.stretch_0 = vec3<f32>(cos(_S27)) * t_0 + vec3<f32>((sin(_S27) * tangent_0.w)) * cross(normal_1, t_0);
    return layers_1;
}

fn lay_glass_0( layers_2 : ptr<function, SurfaceLayers_0>,  glass_1 : vec4<f32>,  absorption_1 : vec4<f32>,  roughness_0 : f32,  front_face_1 : bool)
{
    var _S28 : f32 = glass_1.x;
    var body_0 : bool;
    if((_S28 > 0.0f))
    {
        body_0 = ((glass_1.z) > 0.0f);
    }
    else
    {
        body_0 = false;
    }
    (*layers_2).transmission_0 = _S28;
    (*layers_2).thickness_0 = glass_1.z;
    var turned_0 : f32;
    if(!body_0)
    {
        turned_0 = 1.0f;
    }
    else
    {
        if(front_face_1)
        {
            turned_0 = glass_1.y;
        }
        else
        {
            turned_0 = 1.0f / glass_1.y;
        }
    }
    (*layers_2).bend_0 = turned_0;
    var _S29 : vec3<f32>;
    if(front_face_1)
    {
        _S29 = absorption_1.xyz;
    }
    else
    {
        _S29 = vec3<f32>(0.0f);
    }
    (*layers_2).absorption_0 = _S29;
    if(body_0)
    {
        turned_0 = 0.5f * abs(1.0f - 1.0f / (*layers_2).bend_0);
    }
    else
    {
        turned_0 = 1.0f;
    }
    var alpha_0 : f32 = roughness_0 * roughness_0 * turned_0;
    if((roughness_0 > 0.045000001788139343f))
    {
        body_0 = (alpha_0 > 9.9999997473787516e-05f);
    }
    else
    {
        body_0 = false;
    }
    if(body_0)
    {
        turned_0 = alpha_0;
    }
    else
    {
        turned_0 = 0.0f;
    }
    (*layers_2).through_alpha_0 = turned_0;
    return;
}

fn ggx_energy_coordinates_0( n_dot_v_0 : f32,  roughness_1 : f32) -> vec2<f32>
{
    var low_0 : vec2<f32> = vec2<f32>(pow(9.9999997473787516e-05f, 0.3333333432674408f), sqrt(0.045000001788139343f));
    return (vec2<f32>(pow(clamp(n_dot_v_0, 9.9999997473787516e-05f, 1.0f), 0.3333333432674408f), sqrt(clamp(roughness_1, 0.045000001788139343f, 1.0f))) - low_0) / (vec2<f32>(1.0f) - low_0);
}

fn ggx_energy_weights_0( f_0 : f32) -> vec4<f32>
{
    var g_0 : f32 = 1.0f - f_0;
    return vec4<f32>(g_0 * g_0 * g_0, 4.0f - 6.0f * f_0 * f_0 + 3.0f * f_0 * f_0 * f_0, 4.0f - 6.0f * g_0 * g_0 + 3.0f * g_0 * g_0 * g_0, f_0 * f_0 * f_0) / vec4<f32>(6.0f);
}

fn ggx_energy_fit_0( t_1 : vec2<f32>) -> vec2<f32>
{
    var x_0 : vec2<f32> = t_1 * vec2<f32>(11.0f) + vec2<f32>(1.0f);
    var cell_1 : vec2<f32> = clamp(floor(x_0), vec2<f32>(1.0f), vec2<f32>(11.0f));
    var _S30 : f32 = cell_1.x;
    var _S31 : vec4<f32> = ggx_energy_weights_0(x_0.x - _S30);
    var _S32 : f32 = cell_1.y;
    var _S33 : vec4<f32> = ggx_energy_weights_0(x_0.y - _S32);
    var _S34 : i32 = i32(_S30 - 1.0f) * i32(14) + i32(_S32 - 1.0f);
    var _S35 : vec2<f32> = vec2<f32>(0.0f);
    var i_0 : i32 = i32(0);
    var e_0 : vec2<f32> = _S35;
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
        var row_1 : vec2<f32> = _S35;
        loop
        {
            if((j_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var row_2 : vec2<f32> = row_1 + GGX_ENERGY_COEFFICIENTS_0[_S34 + i_0 * i32(14) + j_0] * vec2<f32>(_S33[j_0]);
            j_0 = j_0 + i32(1);
            row_1 = row_2;
        }
        var e_1 : vec2<f32> = e_0 + row_1 * vec2<f32>(_S31[i_0]);
        i_0 = i_0 + i32(1);
        e_0 = e_1;
    }
    return e_0;
}

fn ggx_energy_0( n_dot_v_1 : f32,  roughness_2 : f32) -> vec2<f32>
{
    return ggx_energy_fit_0(ggx_energy_coordinates_0(n_dot_v_1, roughness_2));
}

fn has_sheen_0( layers_3 : SurfaceLayers_0) -> bool
{
    return ((max(layers_3.sheen_1.x, max(layers_3.sheen_1.y, layers_3.sheen_1.z))) > 0.0f);
}

fn sheen_energy_0( n_dot_v_2 : f32,  roughness_3 : f32) -> f32
{
    var u_0 : f32 = 2.0f * sqrt(clamp(n_dot_v_2, 9.9999997473787516e-05f, 1.0f)) - 1.0f;
    var _S36 : vec4<f32> = vec4<f32>((2.7000000476837158f * sqrt(clamp(roughness_3, 0.070000000298023224f, 1.0f)) - 1.7000000476837158f));
    var _S37 : f32 = u_0 * u_0;
    return exp(dot(((((vec4<f32>(0.62050002813339233f, 1.2259500026702881f, 0.1979299932718277f, -0.2125999927520752f) * _S36 + vec4<f32>(-1.1440900564193726f, -2.0266199111938477f, -1.0843700170516968f, -0.11653999984264374f)) * _S36 + vec4<f32>(0.33842000365257263f, 1.5206600427627563f, 1.5649000406265259f, 0.45194000005722046f)) * _S36 + vec4<f32>(0.027739999815821648f, -1.8876199722290039f, -1.3797199726104736f, -0.24627000093460083f)) * _S36 + vec4<f32>(0.67765998840332031f, 2.0054600238800049f, 1.4270700216293335f, 0.49434998631477356f)) * _S36 + vec4<f32>(-1.1346999406814575f, -1.7041300535202026f, -0.94463998079299927f, -0.4380899965763092f), vec4<f32>(1.0f, u_0, _S37, _S37 * u_0)));
}

fn glass_toward_0( layers_4 : ptr<function, SurfaceLayers_0>,  n_0 : vec3<f32>,  v_1 : vec3<f32>)
{
    var _S38 : f32 = max(dot(n_0, v_1), 9.9999997473787516e-05f);
    var eta_0 : f32 = 1.0f / (*layers_4).bend_0;
    var _S39 : f32 = eta_0 * eta_0;
    var beyond_0 : f32 = 1.0f - _S39 + _S39 * _S38 * _S38;
    var _S40 : vec3<f32>;
    if((beyond_0 > 0.0f))
    {
        _S40 = normalize(v_1 * vec3<f32>(eta_0) + n_0 * vec3<f32>((sqrt(beyond_0) - eta_0 * _S38)));
    }
    else
    {
        _S40 = vec3<f32>(0.0f);
    }
    (*layers_4).through_0 = _S40;
    return;
}

fn stretched_alpha_0( roughness_4 : f32,  strength_0 : f32) -> vec2<f32>
{
    var _S41 : f32 = max(roughness_4, 0.045000001788139343f);
    var across_0 : f32 = _S41 * _S41;
    return vec2<f32>(mix(across_0, 1.0f, strength_0 * strength_0), across_0);
}

fn stretched_frame_0( n_1 : vec3<f32>,  stretch_1 : vec3<f32>,  direction_1 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(direction_1, stretch_1), dot(direction_1, cross(n_1, stretch_1)), dot(direction_1, n_1));
}

fn sample_ggx_visible_normal_0( v_2 : vec3<f32>,  alpha_1 : f32,  u_1 : vec2<f32>) -> vec3<f32>
{
    var vh_0 : vec3<f32> = normalize(vec3<f32>(alpha_1 * v_2.x, alpha_1 * v_2.y, v_2.z));
    var _S42 : f32 = vh_0.x;
    var _S43 : f32 = vh_0.y;
    var length_squared_0 : f32 = _S42 * _S42 + _S43 * _S43;
    var t1_0 : vec3<f32>;
    if((length_squared_0 > 0.0f))
    {
        t1_0 = vec3<f32>(- _S43, _S42, 0.0f) / vec3<f32>(sqrt(length_squared_0));
    }
    else
    {
        t1_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var r_0 : f32 = sqrt(u_1.x);
    var phi_0 : f32 = 6.2831854820251465f * u_1.y;
    var p1_0 : f32 = r_0 * cos(phi_0);
    var s_1 : f32 = 0.5f * (1.0f + vh_0.z);
    var _S44 : f32 = 1.0f - p1_0 * p1_0;
    var p2_0 : f32 = (1.0f - s_1) * sqrt(max(_S44, 0.0f)) + s_1 * (r_0 * sin(phi_0));
    var nh_0 : vec3<f32> = vec3<f32>(p1_0) * t1_0 + vec3<f32>(p2_0) * cross(vh_0, t1_0) + vec3<f32>(sqrt(max(_S44 - p2_0 * p2_0, 0.0f))) * vh_0;
    return normalize(vec3<f32>(alpha_1 * nh_0.x, alpha_1 * nh_0.y, max(nh_0.z, 9.99999997475242708e-07f)));
}

fn stretched_normal_0( v_3 : vec3<f32>,  alpha_2 : vec2<f32>,  u_2 : vec2<f32>) -> vec3<f32>
{
    var h_0 : vec3<f32> = sample_ggx_visible_normal_0(normalize(vec3<f32>(alpha_2 * v_3.xy, v_3.z)), 1.0f, u_2);
    return normalize(vec3<f32>(alpha_2 * h_0.xy, h_0.z));
}

fn stretched_roughness_0( direction_2 : vec3<f32>,  alpha_3 : vec2<f32>) -> f32
{
    var _S45 : vec2<f32> = direction_2.xy;
    var squares_0 : vec2<f32> = _S45 * _S45;
    var aside_0 : f32 = squares_0.x + squares_0.y;
    var wide_0 : f32;
    if((aside_0 > 9.999999960041972e-13f))
    {
        wide_0 = dot(alpha_3 * alpha_3, squares_0) / aside_0;
    }
    else
    {
        wide_0 = alpha_3.x * alpha_3.y;
    }
    return sqrt(sqrt(wide_0));
}

fn smith_k_sampled_0( roughness_5 : f32) -> f32
{
    var _S46 : f32 = max(roughness_5, 0.045000001788139343f);
    return _S46 * _S46 / 2.0f;
}

fn smith_k_analytic_0( roughness_6 : f32) -> f32
{
    var r_1 : f32 = max(roughness_6, 0.045000001788139343f) + 1.0f;
    return r_1 * r_1 / 8.0f;
}

fn stretched_masking_0( direction_3 : vec3<f32>,  alpha_4 : vec2<f32>,  sampled_0 : bool) -> f32
{
    var roughness_7 : f32 = stretched_roughness_0(direction_3, alpha_4);
    var k_0 : f32;
    if(sampled_0)
    {
        k_0 = smith_k_sampled_0(roughness_7);
    }
    else
    {
        k_0 = smith_k_analytic_0(roughness_7);
    }
    var _S47 : f32 = max(direction_3.z, 9.9999997473787516e-05f);
    return _S47 / (_S47 * (1.0f - k_0) + k_0);
}

fn stretched_energy_0( v_4 : vec3<f32>,  alpha_5 : vec2<f32>) -> vec2<f32>
{
    var view_1 : vec3<f32> = vec3<f32>(v_4.xy, max(v_4.z, 9.9999997473787516e-05f));
    var _S48 : vec2<f32> = vec2<f32>(0.0f);
    var i_1 : u32 = u32(0);
    var kept_1 : vec2<f32> = _S48;
    loop
    {
        if((i_1 < u32(32)))
        {
        }
        else
        {
            break;
        }
        var _S49 : f32 = f32(i_1);
        var h_1 : vec3<f32> = stretched_normal_0(view_1, alpha_5, vec2<f32>((_S49 + 0.5f) / 32.0f, fract(_S49 * 0.6180340051651001f + 0.90625f)));
        var v_dot_h_0 : f32 = dot(view_1, h_1);
        var l_0 : vec3<f32> = vec3<f32>((2.0f * v_dot_h_0)) * h_1 - view_1;
        if(((l_0.z) <= 0.0f))
        {
            i_1 = i_1 + u32(1);
            continue;
        }
        var grazing_0 : f32 = pow(clamp(1.0f - v_dot_h_0, 0.0f, 1.0f), 5.0f);
        kept_1 = kept_1 + vec2<f32>(stretched_masking_0(l_0, alpha_5, true)) * vec2<f32>(1.0f - grazing_0, grazing_0);
        i_1 = i_1 + u32(1);
    }
    var aside_1 : vec2<f32> = alpha_5 * view_1.xy;
    var _S50 : f32 = view_1.z;
    return kept_1 * vec2<f32>((stretched_masking_0(view_1, alpha_5, true) / (2.0f * _S50 / (_S50 + sqrt(dot(aside_1, aside_1) + _S50 * _S50)) * 32.0f)));
}

fn layers_toward_0( layers_5 : ptr<function, SurfaceLayers_0>,  n_2 : vec3<f32>,  v_5 : vec3<f32>,  roughness_8 : f32) -> vec2<f32>
{
    if((((*layers_5).coat_0) > 0.0f))
    {
        if(((dot((*layers_5).coat_normal_0, v_5)) < 9.9999997473787516e-05f))
        {
            (*layers_5).coat_normal_0 = n_2;
        }
        (*layers_5).coat_energy_0 = ggx_energy_0(dot((*layers_5).coat_normal_0, v_5), (*layers_5).coat_roughness_0);
    }
    if(has_sheen_0((*layers_5)))
    {
        (*layers_5).sheen_seen_0 = sheen_energy_0(dot(n_2, v_5), (*layers_5).sheen_roughness_0);
    }
    if((((*layers_5).transmission_0) > 0.0f))
    {
        glass_toward_0(&((*layers_5)), n_2, v_5);
    }
    if((((*layers_5).anisotropy_0) > 0.0f))
    {
        var stretch_2 : vec3<f32> = (*layers_5).stretch_0 - n_2 * vec3<f32>(dot(n_2, (*layers_5).stretch_0));
        if(((dot(stretch_2, stretch_2)) < 9.9999997473787516e-05f))
        {
            (*layers_5).anisotropy_0 = 0.0f;
        }
        else
        {
            var _S51 : vec3<f32> = normalize(stretch_2);
            (*layers_5).stretch_0 = _S51;
            var _S52 : vec2<f32> = stretched_alpha_0(roughness_8, (*layers_5).anisotropy_0);
            (*layers_5).stretch_alpha_0 = _S52;
            return stretched_energy_0(stretched_frame_0(n_2, _S51, v_5), _S52);
        }
    }
    return ggx_energy_0(dot(n_2, v_5), roughness_8);
}

fn fresnel_schlick_0( cos_theta_0 : f32,  reflectance_0 : vec4<f32>) -> vec3<f32>
{
    var _S53 : vec3<f32> = reflectance_0.xyz;
    return _S53 + (vec3<f32>(reflectance_0.w) - _S53) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
}

fn dielectric_seen_0( dielectric_0 : vec4<f32>,  layers_6 : SurfaceLayers_0,  n_3 : vec3<f32>) -> vec4<f32>
{
    var _S54 : bool;
    if(((layers_6.transmission_0) <= 0.0f))
    {
        _S54 = true;
    }
    else
    {
        _S54 = ((layers_6.bend_0) >= 1.0f);
    }
    if(_S54)
    {
        return dielectric_0;
    }
    var outside_0 : f32 = dot(n_3, layers_6.through_0);
    if((outside_0 <= 0.0f))
    {
        return vec4<f32>(1.0f);
    }
    var mirrored_0 : vec3<f32> = fresnel_schlick_0(outside_0, dielectric_0);
    return vec4<f32>(mirrored_0, max(mirrored_0.x, max(mirrored_0.y, mirrored_0.z)));
}

fn surface_reflectance_0( albedo_0 : vec3<f32>,  metallic_0 : f32,  dielectric_1 : vec4<f32>) -> vec4<f32>
{
    return mix(dielectric_1, vec4<f32>(albedo_0, 1.0f), vec4<f32>(metallic_0));
}

fn mix_bits_0( x_1 : u32) -> u32
{
    var state_0 : u32 = x_1 * u32(747796405) + u32(2891336453);
    var word_0 : u32 = ((((state_0 >> ((((state_0 >> (u32(28)))) + u32(4))))) ^ (state_0))) * u32(277803737);
    return (((word_0 >> (u32(22)))) ^ (word_0));
}

struct PathRng_0
{
     seed_0 : u32,
     index_2 : u32,
     dimension_0 : u32,
};

fn PathRng_x24init_0( seed_1 : u32,  index_3 : u32,  dimension_1 : u32) -> PathRng_0
{
    var _S55 : PathRng_0;
    _S55.seed_0 = seed_1;
    _S55.index_2 = index_3;
    _S55.dimension_0 = dimension_1;
    return _S55;
}

fn path_rng_seed_0( pixel_index_0 : u32,  stream_0 : u32) -> PathRng_0
{
    return PathRng_x24init_0(mix_bits_0(pixel_index_0), stream_0, u32(0));
}

fn has_layers_0( layers_7 : SurfaceLayers_0) -> bool
{
    var _S56 : bool;
    if(((layers_7.coat_0) > 0.0f))
    {
        _S56 = true;
    }
    else
    {
        _S56 = has_sheen_0(layers_7);
    }
    if(_S56)
    {
        _S56 = true;
    }
    else
    {
        _S56 = ((layers_7.anisotropy_0) > 0.0f);
    }
    if(_S56)
    {
        _S56 = true;
    }
    else
    {
        _S56 = ((layers_7.transmission_0) > 0.0f);
    }
    if(_S56)
    {
        _S56 = true;
    }
    else
    {
        _S56 = ((layers_7.film_0) > 0.0f);
    }
    return _S56;
}

fn specular_lobe_probability_0( albedo_1 : vec3<f32>,  metallic_1 : f32,  reflectance_1 : vec4<f32>,  n_dot_v_3 : f32) -> f32
{
    const LUMA_0 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var fresnel_0 : vec3<f32> = fresnel_schlick_0(n_dot_v_3, reflectance_1);
    var specular_0 : f32 = dot(fresnel_0, LUMA_0);
    return clamp(specular_0 / max(specular_0 + dot((vec3<f32>(1.0f) - fresnel_0) * vec3<f32>((1.0f - metallic_1)) * albedo_1, LUMA_0), 9.99999997475242708e-07f), 0.10000000149011612f, 1.0f);
}

fn orthonormal_basis_0( n_4 : vec3<f32>,  t_2 : ptr<function, vec3<f32>>,  b_1 : ptr<function, vec3<f32>>)
{
    var _S57 : f32 = n_4.z;
    var s_2 : f32;
    if((_S57 >= 0.0f))
    {
        s_2 = 1.0f;
    }
    else
    {
        s_2 = -1.0f;
    }
    var a_1 : f32 = -1.0f / (s_2 + _S57);
    var _S58 : f32 = n_4.x;
    var _S59 : f32 = n_4.y;
    var c_1 : f32 = _S58 * _S59 * a_1;
    (*t_2) = vec3<f32>(1.0f + s_2 * _S58 * _S58 * a_1, s_2 * c_1, - s_2 * _S58);
    (*b_1) = vec3<f32>(c_1, s_2 + _S59 * _S59 * a_1, - _S59);
    return;
}

fn owen_scramble_0( x_2 : u32,  seed_2 : u32) -> u32
{
    var _S60 : u32 = reverseBits(x_2);
    var _S61 : u32 = (((_S60 ^ ((_S60 * u32(1025551850))))) + seed_2) * ((((seed_2 >> (u32(16)))) | (u32(1))));
    var _S62 : u32 = (_S61 ^ ((_S61 * u32(89287766))));
    return reverseBits((_S62 ^ ((_S62 * u32(1403136100)))));
}

fn sobol_second_0( index_4 : u32) -> u32
{
    var x_3 : u32 = reverseBits(index_4);
    var x_4 : u32 = (x_3 ^ (((x_3 << (u32(16))))));
    var x_5 : u32 = (x_4 ^ (((((x_4 & (u32(16711935)))) << (u32(8))))));
    var x_6 : u32 = (x_5 ^ (((((x_5 & (u32(252645135)))) << (u32(4))))));
    var x_7 : u32 = (x_6 ^ (((((x_6 & (u32(858993459)))) << (u32(2))))));
    return (x_7 ^ (((((x_7 & (u32(1431655765)))) << (u32(1))))));
}

fn rng_next_0( rng_0 : ptr<function, PathRng_0>) -> f32
{
    var pair_0 : u32 = mix_bits_0((((*rng_0).seed_0) ^ ((mix_bits_0((((*rng_0).dimension_0) >> (u32(1))))))));
    var index_5 : u32 = owen_scramble_0((*rng_0).index_2, pair_0);
    var second_0 : bool = ((((*rng_0).dimension_0) & (u32(1)))) != u32(0);
    var bits_0 : u32;
    if(second_0)
    {
        bits_0 = sobol_second_0(index_5);
    }
    else
    {
        bits_0 = reverseBits(index_5);
    }
    (*rng_0).dimension_0 = (*rng_0).dimension_0 + u32(1);
    var _S63 : u32;
    if(second_0)
    {
        _S63 = u32(2);
    }
    else
    {
        _S63 = u32(1);
    }
    return f32(owen_scramble_0(bits_0, mix_bits_0((pair_0 ^ (_S63))))) / 4.294967296e+09f;
}

fn rng_next_pair_0( rng_1 : ptr<function, PathRng_0>) -> vec2<f32>
{
    (*rng_1).dimension_0 = (*rng_1).dimension_0 + ((((*rng_1).dimension_0) & (u32(1))));
    var x_8 : f32 = rng_next_0(&((*rng_1)));
    var _S64 : f32 = rng_next_0(&((*rng_1)));
    return vec2<f32>(x_8, _S64);
}

fn cosine_direction_0( n_5 : vec3<f32>,  u_3 : vec2<f32>) -> vec3<f32>
{
    var theta_0 : f32 = 6.2831854820251465f * u_3.x;
    var z_0 : f32 = 2.0f * u_3.y - 1.0f;
    var r_2 : f32 = sqrt(max(1.0f - z_0 * z_0, 0.0f));
    var direction_4 : vec3<f32> = n_5 + vec3<f32>(r_2 * cos(theta_0), r_2 * sin(theta_0), z_0);
    var _S65 : vec3<f32>;
    if(((dot(direction_4, direction_4)) < 9.99999993922529029e-09f))
    {
        _S65 = n_5;
    }
    else
    {
        _S65 = direction_4;
    }
    return _S65;
}

fn ggx_visible_normal_pdf_0( n_dot_v_4 : f32,  n_dot_h_0 : f32,  alpha_6 : f32) -> f32
{
    var a2_0 : f32 = alpha_6 * alpha_6;
    var d_0 : f32 = n_dot_h_0 * n_dot_h_0 * (a2_0 - 1.0f) + 1.0f;
    return a2_0 / (3.1415927410125732f * d_0 * d_0) * (2.0f * n_dot_v_4 / (n_dot_v_4 + sqrt(a2_0 + (1.0f - a2_0) * n_dot_v_4 * n_dot_v_4))) / (4.0f * n_dot_v_4);
}

fn distribution_ggx_0( n_dot_h_1 : f32,  roughness_9 : f32) -> f32
{
    var _S66 : f32 = max(roughness_9, 0.045000001788139343f);
    var a_2 : f32 = _S66 * _S66;
    var a2_1 : f32 = a_2 * a_2;
    var denom_0 : f32 = n_dot_h_1 * n_dot_h_1 * (a2_1 - 1.0f) + 1.0f;
    return a2_1 / (3.1415927410125732f * max(denom_0 * denom_0, 9.99999968265522539e-21f));
}

fn geometry_smith_k_0( n_dot_v_5 : f32,  n_dot_l_0 : f32,  k_1 : f32) -> f32
{
    var _S67 : f32 = 1.0f - k_1;
    return n_dot_v_5 / max(n_dot_v_5 * _S67 + k_1, 9.99999997475242708e-07f) * (n_dot_l_0 / max(n_dot_l_0 * _S67 + k_1, 9.99999997475242708e-07f));
}

fn ggx_single_scatter_0( n_dot_v_6 : f32,  n_dot_l_1 : f32,  n_dot_h_2 : f32,  h_dot_v_0 : f32,  roughness_10 : f32,  reflectance_2 : vec4<f32>,  k_2 : f32) -> vec3<f32>
{
    return vec3<f32>((distribution_ggx_0(n_dot_h_2, roughness_10) * geometry_smith_k_0(n_dot_v_6, n_dot_l_1, k_2))) * fresnel_schlick_0(h_dot_v_0, reflectance_2) / vec3<f32>(max(4.0f * n_dot_v_6 * n_dot_l_1, 9.99999997475242708e-07f));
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

fn brdf_smith_k_0( n_6 : vec3<f32>,  v_6 : vec3<f32>,  l_1 : vec3<f32>,  albedo_3 : vec3<f32>,  metallic_2 : f32,  roughness_11 : f32,  reflectance_5 : vec4<f32>,  radiance_0 : vec3<f32>,  k_3 : f32,  energy_2 : vec2<f32>) -> vec3<f32>
{
    var h_2 : vec3<f32> = normalize(l_1 + v_6);
    var _S68 : f32 = max(dot(n_6, l_1), 0.0f);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_2, reflectance_5)) * vec3<f32>((1.0f - metallic_2)) * lambert_diffuse_0(albedo_3) + multiscatter_gain_0(energy_2, reflectance_5) * ggx_single_scatter_0(max(dot(n_6, v_6), 9.9999997473787516e-05f), _S68, max(dot(n_6, h_2), 0.0f), max(dot(h_2, v_6), 0.0f), max(roughness_11, 0.045000001788139343f), reflectance_5, k_3)) * radiance_0 * vec3<f32>(_S68);
}

fn brdf_sampled_0( n_7 : vec3<f32>,  v_7 : vec3<f32>,  l_2 : vec3<f32>,  albedo_4 : vec3<f32>,  metallic_3 : f32,  roughness_12 : f32,  reflectance_6 : vec4<f32>,  energy_3 : vec2<f32>) -> vec3<f32>
{
    return brdf_smith_k_0(n_7, v_7, l_2, albedo_4, metallic_3, roughness_12, reflectance_6, vec3<f32>(1.0f), smith_k_sampled_0(roughness_12), energy_3);
}

struct Bounce_0
{
     direction_5 : vec3<f32>,
     weight_0 : vec3<f32>,
     pdf_1 : f32,
};

fn bounce_towards_0( direction_6 : vec3<f32>,  n_8 : vec3<f32>,  face_normal_0 : vec3<f32>,  v_8 : vec3<f32>,  albedo_5 : vec3<f32>,  metallic_4 : f32,  roughness_13 : f32,  reflectance_7 : vec4<f32>,  energy_4 : vec2<f32>) -> Bounce_0
{
    var o_2 : Bounce_0;
    var _S69 : vec3<f32> = normalize(direction_6);
    o_2.direction_5 = _S69;
    o_2.weight_0 = vec3<f32>(0.0f);
    o_2.pdf_1 = 0.0f;
    var n_dot_l_2 : f32 = dot(n_8, _S69);
    var _S70 : bool;
    if((n_dot_l_2 <= 0.0f))
    {
        _S70 = true;
    }
    else
    {
        _S70 = ((dot(face_normal_0, o_2.direction_5)) <= 0.0f);
    }
    if(_S70)
    {
        return o_2;
    }
    var _S71 : f32 = max(dot(n_8, v_8), 9.9999997473787516e-05f);
    var specular_1 : f32 = specular_lobe_probability_0(albedo_5, metallic_4, reflectance_7, _S71);
    var _S72 : f32 = specular_1 * ggx_visible_normal_pdf_0(_S71, max(dot(n_8, normalize(v_8 + o_2.direction_5)), 0.0f), roughness_13 * roughness_13) + (1.0f - specular_1) * n_dot_l_2 / 3.1415927410125732f;
    o_2.pdf_1 = _S72;
    o_2.weight_0 = brdf_sampled_0(n_8, v_8, o_2.direction_5, albedo_5, metallic_4, roughness_13, reflectance_7, energy_4) / vec3<f32>(max(_S72, 9.99999997475242708e-07f));
    return o_2;
}

fn sample_bounce_0( n_9 : vec3<f32>,  face_normal_1 : vec3<f32>,  v_9 : vec3<f32>,  albedo_6 : vec3<f32>,  metallic_5 : f32,  roughness_14 : f32,  reflectance_8 : vec4<f32>,  energy_5 : vec2<f32>,  rng_2 : ptr<function, PathRng_0>) -> Bounce_0
{
    var specular_2 : f32 = specular_lobe_probability_0(albedo_6, metallic_5, reflectance_8, max(dot(n_9, v_9), 9.9999997473787516e-05f));
    var alpha_7 : f32 = roughness_14 * roughness_14;
    var t_3 : vec3<f32>;
    var b_2 : vec3<f32>;
    orthonormal_basis_0(n_9, &(t_3), &(b_2));
    var _S73 : vec2<f32> = rng_next_pair_0(&((*rng_2)));
    var u_4 : vec2<f32> = _S73;
    var glossy_0 : bool = ((_S73.x) < specular_2);
    var _S74 : f32;
    if(glossy_0)
    {
        _S74 = u_4.x / specular_2;
    }
    else
    {
        _S74 = (u_4.x - specular_2) / (1.0f - specular_2);
    }
    u_4[i32(0)] = _S74;
    var direction_7 : vec3<f32>;
    if(glossy_0)
    {
        var h_3 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_9, t_3), dot(v_9, b_2), dot(v_9, n_9)), alpha_7, u_4);
        direction_7 = reflect(- v_9, vec3<f32>(h_3.x) * t_3 + vec3<f32>(h_3.y) * b_2 + vec3<f32>(h_3.z) * n_9);
    }
    else
    {
        direction_7 = cosine_direction_0(n_9, u_4);
    }
    return bounce_towards_0(direction_7, n_9, face_normal_1, v_9, albedo_6, metallic_5, roughness_14, reflectance_8, energy_5);
}

fn coat_albedo_0( layers_8 : SurfaceLayers_0) -> f32
{
    return layers_8.coat_0 * specular_albedo_0(layers_8.coat_energy_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f)).x;
}

fn coat_transmission_0( layers_9 : SurfaceLayers_0) -> f32
{
    return 1.0f - coat_albedo_0(layers_9);
}

fn sheen_albedo_0( layers_10 : SurfaceLayers_0) -> vec3<f32>
{
    return layers_10.sheen_1 * vec3<f32>(min(layers_10.sheen_seen_0, 1.0f));
}

fn sheen_transmission_0( layers_11 : SurfaceLayers_0) -> f32
{
    var kept_2 : vec3<f32> = sheen_albedo_0(layers_11);
    return 1.0f - max(kept_2.x, max(kept_2.y, kept_2.z));
}

fn layers_transmission_0( layers_12 : SurfaceLayers_0) -> f32
{
    return coat_transmission_0(layers_12) * sheen_transmission_0(layers_12);
}

fn through_share_0( albedo_7 : vec3<f32>,  metallic_6 : f32,  reflectance_9 : vec4<f32>,  energy_6 : vec2<f32>,  layers_13 : SurfaceLayers_0) -> vec3<f32>
{
    return saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_6, reflectance_9)) * vec3<f32>(((1.0f - metallic_6) * layers_13.transmission_0)) * albedo_7;
}

fn layered_chances_0( albedo_8 : vec3<f32>,  metallic_7 : f32,  reflectance_10 : vec4<f32>,  energy_7 : vec2<f32>,  layers_14 : SurfaceLayers_0) -> vec4<f32>
{
    const LUMA_1 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var mirrored_1 : vec3<f32> = specular_albedo_0(energy_7, reflectance_10);
    var under_all_0 : f32 = layers_transmission_0(layers_14);
    var _S75 : f32 = coat_albedo_0(layers_14);
    var _S76 : f32 = under_all_0 * dot(mirrored_1, LUMA_1);
    var _S77 : f32 = under_all_0 * dot(saturate(vec3<f32>(1.0f) - mirrored_1) * vec3<f32>((1.0f - metallic_7)) * albedo_8 * vec3<f32>((1.0f - layers_14.transmission_0)), LUMA_1);
    var _S78 : f32 = coat_transmission_0(layers_14) * dot(sheen_albedo_0(layers_14), LUMA_1);
    var _S79 : f32;
    if((_S75 > 0.0f))
    {
        _S79 = max(_S75, 0.10000000149011612f);
    }
    else
    {
        _S79 = 0.0f;
    }
    var _S80 : f32;
    if((_S76 > 0.0f))
    {
        _S80 = max(_S76, 0.10000000149011612f);
    }
    else
    {
        _S80 = 0.0f;
    }
    var _S81 : f32;
    if((_S77 > 0.0f))
    {
        _S81 = max(_S77, 0.10000000149011612f);
    }
    else
    {
        _S81 = 0.0f;
    }
    var _S82 : f32;
    if((_S78 > 0.0f))
    {
        _S82 = max(_S78, 0.10000000149011612f);
    }
    else
    {
        _S82 = 0.0f;
    }
    var chances_0 : vec4<f32> = vec4<f32>(_S79, _S80, _S81, _S82);
    var through_1 : f32 = under_all_0 * dot(through_share_0(albedo_8, metallic_7, reflectance_10, energy_7, layers_14), LUMA_1);
    var _S83 : f32 = _S79 + _S80 + _S81 + _S82;
    if((through_1 > 0.0f))
    {
        _S79 = max(through_1, 0.10000000149011612f);
    }
    else
    {
        _S79 = 0.0f;
    }
    return chances_0 / vec4<f32>((_S83 + _S79));
}

fn through_chance_0( chances_1 : vec4<f32>,  layers_15 : SurfaceLayers_0) -> f32
{
    var _S84 : bool;
    if(((layers_15.transmission_0) <= 0.0f))
    {
        _S84 = true;
    }
    else
    {
        var _S85 : vec3<f32> = layers_15.through_0;
        _S84 = ((dot(_S85, _S85)) <= 0.0f);
    }
    if(_S84)
    {
        return 0.0f;
    }
    return saturate(1.0f - (chances_1.x + chances_1.y + chances_1.z + chances_1.w));
}

fn mirrored_direction_0( n_10 : vec3<f32>,  v_10 : vec3<f32>,  alpha_8 : f32,  u_5 : vec2<f32>) -> vec3<f32>
{
    var t_4 : vec3<f32>;
    var b_3 : vec3<f32>;
    orthonormal_basis_0(n_10, &(t_4), &(b_3));
    var h_4 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_10, t_4), dot(v_10, b_3), dot(v_10, n_10)), alpha_8, u_5);
    return normalize(reflect(- v_10, vec3<f32>(h_4.x) * t_4 + vec3<f32>(h_4.y) * b_3 + vec3<f32>(h_4.z) * n_10));
}

fn through_direction_0( n_11 : vec3<f32>,  layers_16 : SurfaceLayers_0,  u_6 : vec2<f32>) -> vec3<f32>
{
    var _S86 : bool;
    if(((layers_16.through_alpha_0) <= 0.0f))
    {
        _S86 = true;
    }
    else
    {
        var _S87 : vec3<f32> = layers_16.through_0;
        _S86 = ((dot(_S87, _S87)) <= 0.0f);
    }
    if(_S86)
    {
        return - layers_16.through_0;
    }
    var mirrored_2 : vec3<f32> = mirrored_direction_0(n_11, layers_16.through_0, layers_16.through_alpha_0, u_6);
    return mirrored_2 - n_11 * vec3<f32>((2.0f * max(dot(n_11, mirrored_2), 0.0f)));
}

fn base_direction_0( n_12 : vec3<f32>,  v_11 : vec3<f32>,  roughness_15 : f32,  layers_17 : SurfaceLayers_0,  u_7 : vec2<f32>) -> vec3<f32>
{
    if(((layers_17.anisotropy_0) <= 0.0f))
    {
        return mirrored_direction_0(n_12, v_11, roughness_15 * roughness_15, u_7);
    }
    var h_5 : vec3<f32> = stretched_normal_0(stretched_frame_0(n_12, layers_17.stretch_0, v_11), layers_17.stretch_alpha_0, u_7);
    return normalize(reflect(- v_11, vec3<f32>(h_5.x) * layers_17.stretch_0 + vec3<f32>(h_5.y) * cross(n_12, layers_17.stretch_0) + vec3<f32>(h_5.z) * n_12));
}

fn scattered_direction_0( n_13 : vec3<f32>,  u_8 : vec2<f32>) -> vec3<f32>
{
    var theta_1 : f32 = 6.2831854820251465f * u_8.x;
    var z_1 : f32 = 2.0f * u_8.y - 1.0f;
    var r_3 : f32 = sqrt(max(1.0f - z_1 * z_1, 0.0f));
    var direction_8 : vec3<f32> = n_13 + vec3<f32>(r_3 * cos(theta_1), r_3 * sin(theta_1), z_1);
    var _S88 : vec3<f32>;
    if(((dot(direction_8, direction_8)) < 9.99999993922529029e-09f))
    {
        _S88 = n_13;
    }
    else
    {
        _S88 = direction_8;
    }
    return normalize(_S88);
}

fn even_direction_0( n_14 : vec3<f32>,  u_9 : vec2<f32>) -> vec3<f32>
{
    var t_5 : vec3<f32>;
    var b_4 : vec3<f32>;
    orthonormal_basis_0(n_14, &(t_5), &(b_4));
    var phi_1 : f32 = 6.2831854820251465f * u_9.x;
    var _S89 : f32 = u_9.y;
    var across_1 : f32 = sqrt(max(1.0f - _S89 * _S89, 0.0f));
    return normalize(vec3<f32>((across_1 * cos(phi_1))) * t_5 + vec3<f32>((across_1 * sin(phi_1))) * b_4 + vec3<f32>(_S89) * n_14);
}

fn goes_through_0( layers_18 : SurfaceLayers_0,  n_15 : vec3<f32>,  l_3 : vec3<f32>) -> bool
{
    var _S90 : bool;
    if(((layers_18.transmission_0) > 0.0f))
    {
        _S90 = ((dot(n_15, l_3)) < 0.0f);
    }
    else
    {
        _S90 = false;
    }
    return _S90;
}

fn layers_face_0( layers_19 : SurfaceLayers_0,  n_16 : vec3<f32>,  l_4 : vec3<f32>) -> bool
{
    var _S91 : bool;
    if(((dot(n_16, l_4)) > 0.0f))
    {
        _S91 = true;
    }
    else
    {
        _S91 = goes_through_0(layers_19, n_16, l_4);
    }
    if(_S91)
    {
        _S91 = true;
    }
    else
    {
        if(((layers_19.coat_0) > 0.0f))
        {
            _S91 = ((dot(layers_19.coat_normal_0, l_4)) > 0.0f);
        }
        else
        {
            _S91 = false;
        }
    }
    return _S91;
}

fn stretched_distribution_0( h_6 : vec3<f32>,  alpha_9 : vec2<f32>) -> f32
{
    var slope_0 : vec2<f32> = h_6.xy / alpha_9;
    var _S92 : f32 = h_6.z;
    var d_1 : f32 = dot(slope_0, slope_0) + _S92 * _S92;
    return 1.0f / (3.1415927410125732f * alpha_9.x * alpha_9.y * d_1 * d_1);
}

fn stretched_pdf_0( v_12 : vec3<f32>,  h_7 : vec3<f32>,  alpha_10 : vec2<f32>) -> f32
{
    var aside_2 : vec2<f32> = alpha_10 * v_12.xy;
    var _S93 : f32 = max(v_12.z, 9.9999997473787516e-05f);
    return stretched_distribution_0(h_7, alpha_10) / (2.0f * (_S93 + sqrt(dot(aside_2, aside_2) + _S93 * _S93)));
}

fn base_pdf_0( n_17 : vec3<f32>,  v_13 : vec3<f32>,  h_8 : vec3<f32>,  roughness_16 : f32,  layers_20 : SurfaceLayers_0) -> f32
{
    if(((layers_20.anisotropy_0) > 0.0f))
    {
        return stretched_pdf_0(stretched_frame_0(n_17, layers_20.stretch_0, v_13), stretched_frame_0(n_17, layers_20.stretch_0, h_8), layers_20.stretch_alpha_0);
    }
    return ggx_visible_normal_pdf_0(max(dot(n_17, v_13), 9.9999997473787516e-05f), max(dot(n_17, h_8), 0.0f), roughness_16 * roughness_16);
}

fn narrow_mirror_density_0( n_18 : vec3<f32>,  u_10 : vec3<f32>,  l_5 : vec3<f32>,  alpha_11 : f32) -> f32
{
    var h_9 : vec3<f32> = u_10 + l_5;
    var size_0 : f32 = dot(h_9, h_9);
    var _S94 : bool;
    if((size_0 < 9.999999960041972e-13f))
    {
        _S94 = true;
    }
    else
    {
        _S94 = ((dot(n_18, h_9)) <= 0.0f);
    }
    if(_S94)
    {
        return 0.0f;
    }
    var h_10 : vec3<f32> = h_9 / vec3<f32>(sqrt(size_0));
    var aside_3 : vec3<f32> = cross(n_18, h_10);
    var n_dot_h_3 : f32 = dot(n_18, h_10);
    var _S95 : f32 = max(dot(n_18, u_10), 9.9999997473787516e-05f);
    var a2_2 : f32 = alpha_11 * alpha_11;
    var d_2 : f32 = n_dot_h_3 * n_dot_h_3 * a2_2 + dot(aside_3, aside_3);
    return a2_2 * (2.0f / (_S95 + sqrt(a2_2 + (1.0f - a2_2) * _S95 * _S95))) / (12.566370964050293f * d_2 * d_2);
}

fn through_density_0( layers_21 : SurfaceLayers_0,  n_19 : vec3<f32>,  l_6 : vec3<f32>) -> f32
{
    var down_0 : f32 = - dot(n_19, l_6);
    var _S96 : bool;
    if((down_0 <= 0.0f))
    {
        _S96 = true;
    }
    else
    {
        _S96 = ((layers_21.through_alpha_0) <= 0.0f);
    }
    if(_S96)
    {
        _S96 = true;
    }
    else
    {
        _S96 = ((dot(n_19, layers_21.through_0)) <= 0.0f);
    }
    if(_S96)
    {
        return 0.0f;
    }
    return narrow_mirror_density_0(n_19, layers_21.through_0, l_6 + vec3<f32>((2.0f * down_0)) * n_19, layers_21.through_alpha_0) + narrow_mirror_density_0(n_19, layers_21.through_0, l_6, layers_21.through_alpha_0);
}

fn layered_pdf_0( n_20 : vec3<f32>,  v_14 : vec3<f32>,  l_7 : vec3<f32>,  roughness_17 : f32,  layers_22 : SurfaceLayers_0,  chances_2 : vec4<f32>) -> f32
{
    var h_11 : vec3<f32> = normalize(v_14 + l_7);
    var mirrored_3 : f32;
    if(((dot(n_20, h_11)) > 0.0f))
    {
        mirrored_3 = chances_2.y * base_pdf_0(n_20, v_14, h_11, roughness_17, layers_22);
    }
    else
    {
        mirrored_3 = 0.0f;
    }
    var _S97 : f32 = dot(n_20, l_7);
    var pdf_2 : f32 = mirrored_3 + chances_2.z * max(_S97, 0.0f) / 3.1415927410125732f;
    var pdf_3 : f32;
    if((_S97 > 0.0f))
    {
        pdf_3 = pdf_2 + chances_2.w / 6.2831854820251465f;
    }
    else
    {
        pdf_3 = pdf_2;
    }
    var _S98 : f32 = chances_2.x;
    var _S99 : bool;
    if((_S98 > 0.0f))
    {
        _S99 = ((dot(layers_22.coat_normal_0, h_11)) > 0.0f);
    }
    else
    {
        _S99 = false;
    }
    if(_S99)
    {
        var _S100 : f32 = layers_22.coat_roughness_0;
        pdf_3 = pdf_3 + _S98 * ggx_visible_normal_pdf_0(max(dot(layers_22.coat_normal_0, v_14), 9.9999997473787516e-05f), max(dot(layers_22.coat_normal_0, h_11), 0.0f), _S100 * _S100);
    }
    return pdf_3 + through_chance_0(chances_2, layers_22) * through_density_0(layers_22, n_20, l_7);
}

fn stretched_brdf_0( v_15 : vec3<f32>,  l_8 : vec3<f32>,  albedo_9 : vec3<f32>,  metallic_8 : f32,  alpha_12 : vec2<f32>,  reflectance_11 : vec4<f32>,  radiance_1 : vec3<f32>,  energy_8 : vec2<f32>,  sampled_1 : bool) -> vec3<f32>
{
    var _S101 : f32 = l_8.z;
    if((_S101 <= 0.0f))
    {
        return vec3<f32>(0.0f);
    }
    var h_12 : vec3<f32> = normalize(v_15 + l_8);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_8, reflectance_11)) * vec3<f32>((1.0f - metallic_8)) * lambert_diffuse_0(albedo_9) + multiscatter_gain_0(energy_8, reflectance_11) * fresnel_schlick_0(max(dot(h_12, v_15), 0.0f), reflectance_11) * vec3<f32>((stretched_distribution_0(h_12, alpha_12) * (stretched_masking_0(v_15, alpha_12, sampled_1) * stretched_masking_0(l_8, alpha_12, sampled_1)) / max(4.0f * max(v_15.z, 9.9999997473787516e-05f) * _S101, 9.99999997475242708e-07f)))) * radiance_1 * vec3<f32>(_S101);
}

fn base_brdf_0( n_21 : vec3<f32>,  v_16 : vec3<f32>,  l_9 : vec3<f32>,  albedo_10 : vec3<f32>,  metallic_9 : f32,  roughness_18 : f32,  reflectance_12 : vec4<f32>,  radiance_2 : vec3<f32>,  energy_9 : vec2<f32>,  layers_23 : SurfaceLayers_0,  sampled_2 : bool) -> vec3<f32>
{
    if(((layers_23.anisotropy_0) > 0.0f))
    {
        return stretched_brdf_0(stretched_frame_0(n_21, layers_23.stretch_0, v_16), stretched_frame_0(n_21, layers_23.stretch_0, l_9), albedo_10, metallic_9, layers_23.stretch_alpha_0, reflectance_12, radiance_2, energy_9, sampled_2);
    }
    var k_4 : f32;
    if(sampled_2)
    {
        k_4 = smith_k_sampled_0(roughness_18);
    }
    else
    {
        k_4 = smith_k_analytic_0(roughness_18);
    }
    return brdf_smith_k_0(n_21, v_16, l_9, albedo_10, metallic_9, roughness_18, reflectance_12, radiance_2, k_4, energy_9);
}

fn sheen_hiding_0( cosine_0 : f32,  roughness_19 : f32) -> f32
{
    var smoothness_0 : f32 = 1.0f - roughness_19 * roughness_19;
    var t_6 : f32 = smoothness_0 * smoothness_0;
    var a_3 : f32 = mix(21.547300338745117f, 25.324499130249023f, t_6);
    var b_5 : f32 = mix(3.8298699855804443f, 3.324350118637085f, t_6);
    var c_2 : f32 = mix(0.19822999835014343f, 0.16800999641418457f, t_6);
    var d_3 : f32 = mix(-1.9775999784469604f, -1.2739299535751343f, t_6);
    var e_2 : f32 = mix(-4.3205399513244629f, -4.8596701622009277f, t_6);
    var x_9 : f32 = clamp(cosine_0, 9.9999997473787516e-05f, 1.0f);
    var _S102 : bool = (x_9 < 0.5f);
    var near_0 : f32;
    if(_S102)
    {
        near_0 = x_9;
    }
    else
    {
        near_0 = 1.0f - x_9;
    }
    var curve_0 : f32 = a_3 / (1.0f + b_5 * pow(max(near_0, 1.00000001168609742e-07f), c_2)) + d_3 * near_0 + e_2;
    if(_S102)
    {
        return exp(curve_0);
    }
    return exp(2.0f * (a_3 / (1.0f + b_5 * pow(0.5f, c_2)) + d_3 * 0.5f + e_2) - curve_0);
}

fn sheen_distribution_0( n_dot_h_4 : f32,  roughness_20 : f32) -> f32
{
    var power_0 : f32 = 1.0f / (roughness_20 * roughness_20);
    return (2.0f + power_0) * pow(max(1.0f - n_dot_h_4 * n_dot_h_4, 1.00000001168609742e-07f), 0.5f * power_0) / 6.2831854820251465f;
}

fn sheen_lobe_0( n_22 : vec3<f32>,  v_17 : vec3<f32>,  l_10 : vec3<f32>,  roughness_21 : f32) -> f32
{
    var n_dot_l_3 : f32 = dot(n_22, l_10);
    if((n_dot_l_3 <= 0.0f))
    {
        return 0.0f;
    }
    var _S103 : f32 = max(dot(n_22, v_17), 9.9999997473787516e-05f);
    return sheen_distribution_0(saturate(dot(n_22, normalize(v_17 + l_10))), roughness_21) / ((1.0f + sheen_hiding_0(_S103, roughness_21) + sheen_hiding_0(n_dot_l_3, roughness_21)) * 4.0f * _S103);
}

fn layered_brdf_0( n_23 : vec3<f32>,  v_18 : vec3<f32>,  l_11 : vec3<f32>,  albedo_11 : vec3<f32>,  metallic_10 : f32,  roughness_22 : f32,  reflectance_13 : vec4<f32>,  radiance_3 : vec3<f32>,  energy_10 : vec2<f32>,  layers_24 : SurfaceLayers_0,  sampled_3 : bool) -> vec3<f32>
{
    var below_0 : vec3<f32>;
    if(goes_through_0(layers_24, n_23, l_11))
    {
        below_0 = through_share_0(albedo_11, metallic_10, reflectance_13, energy_10, layers_24) * radiance_3 * vec3<f32>(through_density_0(layers_24, n_23, l_11));
    }
    else
    {
        below_0 = base_brdf_0(n_23, v_18, l_11, albedo_11 * vec3<f32>((1.0f - layers_24.transmission_0)), metallic_10, roughness_22, reflectance_13, radiance_3, energy_10, layers_24, sampled_3);
    }
    if(has_sheen_0(layers_24))
    {
        below_0 = below_0 * vec3<f32>(sheen_transmission_0(layers_24)) + layers_24.sheen_1 * radiance_3 * vec3<f32>((sheen_lobe_0(n_23, v_18, l_11, layers_24.sheen_roughness_0) / max(layers_24.sheen_seen_0, 1.0f)));
    }
    if(((layers_24.coat_0) <= 0.0f))
    {
        return below_0;
    }
    if(((dot(layers_24.coat_normal_0, l_11)) <= 0.0f))
    {
        return below_0 * vec3<f32>(coat_transmission_0(layers_24));
    }
    var coat_k_0 : f32;
    if(sampled_3)
    {
        coat_k_0 = smith_k_sampled_0(layers_24.coat_roughness_0);
    }
    else
    {
        coat_k_0 = smith_k_analytic_0(layers_24.coat_roughness_0);
    }
    return below_0 * vec3<f32>(coat_transmission_0(layers_24)) + brdf_smith_k_0(layers_24.coat_normal_0, v_18, l_11, vec3<f32>(0.0f), 0.0f, layers_24.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), radiance_3, coat_k_0, layers_24.coat_energy_0) * vec3<f32>(layers_24.coat_0);
}

fn layered_sampled_0( n_24 : vec3<f32>,  v_19 : vec3<f32>,  l_12 : vec3<f32>,  albedo_12 : vec3<f32>,  metallic_11 : f32,  roughness_23 : f32,  reflectance_14 : vec4<f32>,  energy_11 : vec2<f32>,  layers_25 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_brdf_0(n_24, v_19, l_12, albedo_12, metallic_11, roughness_23, reflectance_14, vec3<f32>(1.0f), energy_11, layers_25, true);
}

fn layered_towards_0( direction_9 : vec3<f32>,  n_25 : vec3<f32>,  face_normal_2 : vec3<f32>,  v_20 : vec3<f32>,  albedo_13 : vec3<f32>,  metallic_12 : f32,  roughness_24 : f32,  reflectance_15 : vec4<f32>,  energy_12 : vec2<f32>,  layers_26 : SurfaceLayers_0) -> Bounce_0
{
    if(!has_layers_0(layers_26))
    {
        return bounce_towards_0(direction_9, n_25, face_normal_2, v_20, albedo_13, metallic_12, roughness_24, reflectance_15, energy_12);
    }
    var o_3 : Bounce_0;
    var _S104 : vec3<f32> = normalize(direction_9);
    o_3.direction_5 = _S104;
    o_3.weight_0 = vec3<f32>(0.0f);
    o_3.pdf_1 = 0.0f;
    var side_0 : f32;
    if(goes_through_0(layers_26, n_25, _S104))
    {
        side_0 = -1.0f;
    }
    else
    {
        side_0 = 1.0f;
    }
    var _S105 : bool;
    if(((dot(face_normal_2, o_3.direction_5) * side_0) <= 0.0f))
    {
        _S105 = true;
    }
    else
    {
        _S105 = !layers_face_0(layers_26, n_25, o_3.direction_5);
    }
    if(_S105)
    {
        return o_3;
    }
    var _S106 : f32 = layered_pdf_0(n_25, v_20, o_3.direction_5, roughness_24, layers_26, layered_chances_0(albedo_13, metallic_12, reflectance_15, energy_12, layers_26));
    o_3.pdf_1 = _S106;
    o_3.weight_0 = layered_sampled_0(n_25, v_20, o_3.direction_5, albedo_13, metallic_12, roughness_24, reflectance_15, energy_12, layers_26) / vec3<f32>(max(_S106, 9.99999997475242708e-07f));
    return o_3;
}

fn layered_bounce_0( n_26 : vec3<f32>,  face_normal_3 : vec3<f32>,  v_21 : vec3<f32>,  albedo_14 : vec3<f32>,  metallic_13 : f32,  roughness_25 : f32,  reflectance_16 : vec4<f32>,  energy_13 : vec2<f32>,  layers_27 : SurfaceLayers_0,  rng_3 : ptr<function, PathRng_0>) -> Bounce_0
{
    if(!has_layers_0(layers_27))
    {
        var _S107 : Bounce_0 = sample_bounce_0(n_26, face_normal_3, v_21, albedo_14, metallic_13, roughness_25, reflectance_16, energy_13, &((*rng_3)));
        return _S107;
    }
    var chances_3 : vec4<f32> = layered_chances_0(albedo_14, metallic_13, reflectance_16, energy_13, layers_27);
    var u_11 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
    var _S108 : f32 = chances_3.x;
    var _S109 : f32 = chances_3.y;
    var glossy_1 : f32 = _S108 + _S109;
    var through_2 : f32 = through_chance_0(chances_3, layers_27);
    var _S110 : bool;
    if((through_2 > 0.0f))
    {
        _S110 = ((u_11.x) >= (1.0f - through_2));
    }
    else
    {
        _S110 = false;
    }
    var direction_10 : vec3<f32>;
    if(_S110)
    {
        var direction_11 : vec3<f32> = through_direction_0(n_26, layers_27, vec2<f32>(saturate((u_11.x - 1.0f + through_2) / through_2), u_11.y));
        if(((layers_27.through_alpha_0) <= 0.0f))
        {
            var clear_0 : Bounce_0;
            clear_0.direction_5 = direction_11;
            clear_0.pdf_1 = 9.99999995904e+11f;
            var _S111 : vec3<f32> = through_share_0(albedo_14, metallic_13, reflectance_16, energy_13, layers_27) * vec3<f32>((layers_transmission_0(layers_27) / through_2));
            var _S112 : f32;
            if(((dot(face_normal_3, direction_11)) < 0.0f))
            {
                _S112 = 1.0f;
            }
            else
            {
                _S112 = 0.0f;
            }
            clear_0.weight_0 = _S111 * vec3<f32>(_S112);
            return clear_0;
        }
        direction_10 = direction_11;
    }
    else
    {
        var _S113 : f32 = u_11.x;
        if((_S113 < _S108))
        {
            var _S114 : f32 = layers_27.coat_roughness_0;
            direction_10 = mirrored_direction_0(layers_27.coat_normal_0, v_21, _S114 * _S114, vec2<f32>(_S113 / _S108, u_11.y));
        }
        else
        {
            if((_S113 < glossy_1))
            {
                direction_10 = base_direction_0(n_26, v_21, roughness_25, layers_27, vec2<f32>((_S113 - _S108) / _S109, u_11.y));
            }
            else
            {
                var _S115 : f32 = chances_3.z;
                if((_S113 < (glossy_1 + _S115)))
                {
                    _S110 = true;
                }
                else
                {
                    _S110 = ((chances_3.w) <= 0.0f);
                }
                if(_S110)
                {
                    direction_10 = scattered_direction_0(n_26, vec2<f32>(saturate((_S113 - glossy_1) / max(_S115, 9.99999997475242708e-07f)), u_11.y));
                }
                else
                {
                    direction_10 = even_direction_0(n_26, vec2<f32>(saturate((_S113 - glossy_1 - _S115) / chances_3.w), u_11.y));
                }
            }
        }
    }
    return layered_towards_0(direction_10, n_26, face_normal_3, v_21, albedo_14, metallic_13, roughness_25, reflectance_16, energy_13, layers_27);
}

fn power_heuristic_0( pdf_4 : f32,  other_0 : f32) -> f32
{
    var _S116 : f32;
    if((other_0 > 0.0f))
    {
        var _S117 : f32 = pdf_4 * pdf_4;
        _S116 = _S117 / (_S117 + other_0 * other_0);
    }
    else
    {
        _S116 = 1.0f;
    }
    return _S116;
}

@compute
@workgroup_size(1, 1, 1)
fn cs_layered_furnace(@builtin(global_invocation_id) id_0 : vec3<u32>)
{
    var _S118 : FurnaceTable_0 = furnace_table_0();
    var _S119 : u32 = id_0.x;
    var row_3 : u32 = _S119 / u32(16);
    var given_0 : FurnaceSurface_std430_0 = furnaceSurfaces_0[row_3];
    var n_27 : vec3<f32> = given_0.normal_0.xyz;
    var face_normal_4 : vec3<f32> = given_0.vertex_normal_0.xyz;
    var v_22 : vec3<f32> = given_0.view_0.xyz;
    var albedo_15 : vec3<f32> = vec3<f32>(given_0.view_0.w);
    var metallic_14 : f32 = given_0.normal_0.w;
    var roughness_26 : f32 = given_0.vertex_normal_0.w;
    var layers_28 : SurfaceLayers_0 = material_layers_0(given_0.lobes_0, given_0.sheen_0, face_normal_4, vec4<f32>(1.0f, 0.0f, 0.0f, 1.0f), true);
    var _S120 : vec4<f32> = vec4<f32>(0.0f);
    lay_glass_0(&(layers_28), given_0.glass_0, _S120, roughness_26, ((given_0.glass_0.w) > 0.5f));
    var _S121 : vec2<f32> = layers_toward_0(&(layers_28), n_27, v_22, roughness_26);
    var _S122 : vec4<f32> = surface_reflectance_0(albedo_15, metallic_14, dielectric_seen_0(vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), layers_28, n_27));
    var i_2 : u32 = u32(0);
    var sum_0 : vec4<f32> = _S120;
    loop
    {
        if((i_2 < u32(4096)))
        {
        }
        else
        {
            break;
        }
        var rng_4 : PathRng_0 = path_rng_seed_0(row_3, _S119 % u32(16) * u32(4096) + i_2);
        var next_0 : Bounce_0 = layered_bounce_0(n_27, face_normal_4, v_22, albedo_15, metallic_14, roughness_26, _S122, _S121, layers_28, &(rng_4));
        var pick_1 : vec2<f32> = rng_next_pair_0(&(rng_4));
        var _S123 : vec2<f32> = rng_next_pair_0(&(rng_4));
        var sky_0 : SkyDraw_0 = draw_sky_0(_S118, pick_1, _S123);
        var asked_0 : Bounce_0 = layered_towards_0(sky_0.direction_0, n_27, face_normal_4, v_22, albedo_15, metallic_14, roughness_26, _S122, _S121, layers_28);
        var _S124 : f32 = next_0.weight_0.x;
        var both_0 : f32 = _S124 * power_heuristic_0(next_0.pdf_1, sky_table_pdf_0(_S118, next_0.direction_5));
        var both_1 : f32;
        if(((sky_0.pdf_0) > 0.0f))
        {
            both_1 = both_0 + asked_0.weight_0.x * (asked_0.pdf_1 / sky_0.pdf_0 * power_heuristic_0(sky_0.pdf_0, asked_0.pdf_1));
        }
        else
        {
            both_1 = both_0;
        }
        var u_12 : vec2<f32> = rng_next_pair_0(&(rng_4));
        var up_0 : f32 = 2.0f * u_12.y - 1.0f;
        var across_2 : f32 = sqrt(max(1.0f - up_0 * up_0, 0.0f));
        var _S125 : f32 = 6.2831854820251465f * u_12.x;
        var even_0 : Bounce_0 = layered_towards_0(vec3<f32>(across_2 * cos(_S125), across_2 * sin(_S125), up_0), n_27, face_normal_4, v_22, albedo_15, metallic_14, roughness_26, _S122, _S121, layers_28);
        var _S126 : f32;
        if(((next_0.pdf_1) > 0.0f))
        {
            _S126 = 1.0f;
        }
        else
        {
            _S126 = 0.0f;
        }
        var sum_1 : vec4<f32> = sum_0 + vec4<f32>(_S124, both_1, _S126, 12.566370964050293f * even_0.pdf_1);
        i_2 = i_2 + u32(1);
        sum_0 = sum_1;
    }
    furnaceResults_0[_S119] = sum_0 / vec4<f32>(4096.0f);
    return;
}

