#include "CDSClassRegistry.h"

static CDSClassRegistry rootInterface(IDSInterface::InterfaceId);
CDSClassRegistry referencedInterface(IDSReferenced::InterfaceId);
CDSClassRegistry clonableInterface(IDSClonable::InterfaceId);
