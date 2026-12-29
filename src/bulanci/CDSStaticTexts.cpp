#include "CDSStaticTexts.h"
#include "CDSClassRegistry.h"

DS_REGISTER_INTERFACE(IDSTexts);

DS_IMPLEMENT_CLASS(CDSStaticTexts, CDSObject);
DS_IMPLEMENT_INTERFACE(CDSStaticTexts, IDSTexts, textsLink);
