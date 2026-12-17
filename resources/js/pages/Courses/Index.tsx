import {
    Badge,
    Button,
    Callout,
    Card,
    Dropdown,
    Heading,
    Input,
    Pagination,
    Select,
    Separator,
    Table,
    Text,
    type Paginator,
} from '@fluxui-dev/react';
import {
    ArrowDownTrayIcon,
    ArrowUturnLeftIcon,
    ClockIcon,
    EllipsisHorizontalIcon,
    PencilSquareIcon,
    PlusIcon,
    TrashIcon,
} from '@fluxui-dev/react/icons';
import { Head, router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import SoftwareModal, { openSoftwareModal, type Software } from '@/components/SoftwareModal';
import AppLayout, { formatDate, type SharedProps } from '@/layouts/AppLayout';

interface Course {
    id: number;
    code: string;
    title: string;
    software: Software[];
    signed_off: boolean;
}

interface School {
    id: number;
    name: string;
    course_prefix: string;
}

interface Filters {
    school: string;
    course: string;
}

interface Props {
    academicSession: string;
    courses: Paginator & { data: Course[] };
    schools: School[];
    filters: Filters;
    canEdit: boolean;
    isPastYear: boolean;
    academicSessions: { id: number; name: string }[];
    requestPeriod: { requests_open_on: string | null; requests_close_on: string | null };
}

export default function Index({
    academicSession,
    courses,
    schools,
    filters,
    canEdit,
    isPastYear,
    academicSessions,
    requestPeriod,
}: Props) {
    const { auth } = usePage<SharedProps>().props;
    const [school, setSchool] = useState(filters.school);
    const [course, setCourse] = useState(filters.course);
    const firstRender = useRef(true);

    useEffect(() => {
        if (firstRender.current) {
            firstRender.current = false;
            return;
        }

        const timer = setTimeout(() => {
            const query = Object.fromEntries(
                Object.entries({ school, course }).filter(([, value]) => value.trim() !== ''),
            );

            router.get('/', query, { preserveState: true, preserveScroll: true, replace: true });
        }, 300);

        return () => clearTimeout(timer);
    }, [school, course]);

    return (
        <AppLayout>
            <Head title="Lab software" />

            <div>
                <div className="flex flex-col justify-between gap-4 md:flex-row md:items-center">
                    <div>
                        <Heading size="xl" level={1}>
                            <span>Lab software</span>
                            {academicSessions.length > 0 ? (
                                <Dropdown className="pl-2" title="Change academic session">
                                    <Dropdown.Trigger>
                                        <Button
                                            size="sm"
                                            variant="ghost"
                                            iconTrailing={ClockIcon}
                                            className="-ml-2"
                                        ></Button>
                                    </Dropdown.Trigger>
                                    <Dropdown.Menu>
                                        {academicSessions.map((choice) => (
                                            <Dropdown.Item
                                                key={choice.id}
                                                href={`/academic-sessions/${choice.id}/switch`}
                                                method="post"
                                            >
                                                {choice.name}
                                            </Dropdown.Item>
                                        ))}
                                    </Dropdown.Menu>
                                </Dropdown>
                            ) : (
                                <Text>Session {academicSession}</Text>
                            )}
                        </Heading>
                    </div>

                    <div className="flex gap-2">
                        {auth.user?.isAdmin && (
                            <Button
                                icon={ArrowDownTrayIcon}
                                variant="ghost"
                                onClick={() => (window.location.href = '/exports/software')}
                                title="Export to excel"
                            ></Button>
                        )}
                        {canEdit && (
                            <Button
                                icon={PlusIcon}
                                variant="filled"
                                onClick={() => openSoftwareModal({ courseCode: '', lab: null })}
                                title="Request new software"
                            >
                                Request new software
                            </Button>
                        )}
                    </div>
                </div>

                {isPastYear && (
                    <Callout
                        className="mt-6"
                        variant="warning"
                        heading={`You're looking at ${academicSession}`}
                        text={`Past academic years can't be changed. Switch back to ${academicSessions[0]?.name} to make changes.`}
                    />
                )}

                {!canEdit && !isPastYear && (
                    <Callout
                        className="mt-6"
                        variant="secondary"
                        heading="Software requests are closed"
                        text={requestsClosedMessage(requestPeriod)}
                    />
                )}

                <Separator className="mt-6" />

                <div className="flex flex-col gap-2 pt-6 md:flex-row">
                    <Select label="Filter by school" value={school} onValueChange={setSchool}>
                        <Select.Option value="">All</Select.Option>
                        {schools.map((school) => (
                            <Select.Option key={school.id} value={school.course_prefix}>
                                {school.name}
                            </Select.Option>
                        ))}
                    </Select>

                    <Input label="Course" placeholder="Eg, ENG1234" value={course} onValueChange={setCourse} />
                </div>

                <Separator className="mt-6" />

                {courses.data.length === 0 && <Text className="mt-6">No courses match those filters.</Text>}

                {courses.data.map((course) => (
                    <Card key={course.id} className="mt-6 space-y-6">
                        <div className="flex flex-col justify-between gap-4 md:flex-row md:items-start">
                            <div>
                                <Heading size="lg" level={2}>
                                    {course.code}
                                </Heading>
                                <Text>{course.title}</Text>
                            </div>

                            <div className="flex min-h-8 items-center gap-2">
                                {course.signed_off && <Badge color="green">Signed off</Badge>}
                                {canEdit && !course.signed_off && (
                                    <Button
                                        href={`/courses/${course.id}/sign-off`}
                                        method="post"
                                        preserveScroll
                                        size="sm"
                                        variant="filled"
                                    >
                                        Sign off
                                    </Button>
                                )}
                                {canEdit && (
                                    <Button
                                        icon={PlusIcon}
                                        size="sm"
                                        variant="filled"
                                        onClick={() =>
                                            openSoftwareModal({
                                                courseCode: course.code,
                                                lab: course.software[0]?.lab ?? null,
                                            })
                                        }
                                    >
                                        Request software
                                    </Button>
                                )}
                            </div>
                        </div>

                        <Table>
                            <Table.Columns>
                                <Table.Column className="w-1/2">Package</Table.Column>
                                <Table.Column>Version</Table.Column>
                                <Table.Column className="hidden md:table-cell">O/S</Table.Column>
                                <Table.Column className="hidden md:table-cell">Lab</Table.Column>
                                <Table.Column className="w-0">
                                    <span className="sr-only">Actions</span>
                                </Table.Column>
                            </Table.Columns>
                            <Table.Rows>
                                {course.software.map((software) => (
                                    <Table.Row key={software.id}>
                                        <Table.Cell>
                                            {software.removed_at && (
                                                <Badge color="red" rounded className="mr-2">
                                                    Marked for removal
                                                </Badge>
                                            )}
                                            {software.name}
                                        </Table.Cell>
                                        <Table.Cell>{software.version}</Table.Cell>
                                        <Table.Cell className="hidden md:table-cell">
                                            {software.os.join(', ')}
                                        </Table.Cell>
                                        <Table.Cell className="hidden md:table-cell">{software.lab}</Table.Cell>
                                        <Table.Cell>
                                            {canEdit && (
                                                <Dropdown align="end">
                                                    <Dropdown.Trigger>
                                                        <Button
                                                            icon={EllipsisHorizontalIcon}
                                                            size="sm"
                                                            variant="ghost"
                                                            inset="top bottom"
                                                            tooltip={`Actions for ${software.name}`}
                                                        />
                                                    </Dropdown.Trigger>
                                                    <Dropdown.Menu>
                                                        <Dropdown.Item
                                                            icon={PencilSquareIcon}
                                                            onClick={() =>
                                                                openSoftwareModal({
                                                                    software,
                                                                    courseCode: course.code,
                                                                    lab: software.lab,
                                                                })
                                                            }
                                                        >
                                                            Change
                                                        </Dropdown.Item>
                                                        <Dropdown.Separator />
                                                        {software.removed_at ? (
                                                            <Dropdown.Item
                                                                icon={ArrowUturnLeftIcon}
                                                                href={`/software/${software.id}/removal`}
                                                                method="delete"
                                                                preserveScroll
                                                            >
                                                                Keep it after all
                                                            </Dropdown.Item>
                                                        ) : (
                                                            <Dropdown.Item
                                                                icon={TrashIcon}
                                                                variant="danger"
                                                                href={`/software/${software.id}/removal`}
                                                                method="post"
                                                                preserveScroll
                                                            >
                                                                Remove
                                                            </Dropdown.Item>
                                                        )}
                                                    </Dropdown.Menu>
                                                </Dropdown>
                                            )}
                                        </Table.Cell>
                                    </Table.Row>
                                ))}
                            </Table.Rows>
                        </Table>
                    </Card>
                ))}

                <Pagination paginator={courses} scrollTo className="mt-6" />
            </div>

            <SoftwareModal />
        </AppLayout>
    );
}

function requestsClosedMessage({ requests_open_on }: Props['requestPeriod']): string {
    const today = new Date().toLocaleDateString('en-CA');

    if (requests_open_on && requests_open_on > today) {
        return `You can sign off courses and request software from ${formatDate(requests_open_on)}.`;
    }

    return 'You can still see what is installed for each course.';
}
